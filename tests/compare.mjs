// The fixture runs in a browser. No React or test code is linked by Rust consumers.
import { reference } from './reference.jsx';
const scheme = new URL(location.href).searchParams.get('scheme') === 'light' ? 'light' : 'dark';
document.documentElement.dataset.mantineColorScheme = scheme;
const tick = () => new Promise(resolve => setTimeout(resolve, 30));
const frames = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
const fields = ['color', 'backgroundColor', 'backgroundImage', 'borderTopColor', 'borderTopStyle', 'borderTopWidth',
  'borderRadius', 'boxShadow', 'fontFamily', 'fontSize', 'fontWeight', 'lineHeight', 'padding', 'display', 'opacity', 'textAlign', 'gap'];
function measure(elem) {
  const box = elem.getBoundingClientRect();
  const css = getComputedStyle(elem);
  const values = Object.fromEntries(fields.map(field => [field, css[field]]));
  if (elem.matches('.mantine-RingProgress-curve, .mantine-SemiCircleProgress-svg circle')) {
    for (const field of ['stroke', 'strokeWidth', 'strokeLinecap', 'strokeDasharray', 'strokeDashoffset', 'strokeOpacity'])
      values[field] = css[field];
  }
  if (elem.matches('.mantine-RingProgress-svg, .mantine-SemiCircleProgress-svg')) values.transform = css.transform;
  return { tag: elem.tagName, width: box.width, height: box.height, ...values };
}

async function compare() {
  const { default: init } = await import('./fixture.js');
  await init({ module_or_path: '/fixture_bg.wasm' });
  const rust = document.getElementById('rust');
  const react = document.getElementById('react');
  reference(react, scheme);
  await document.fonts.ready;
  const viewport = root => root.querySelector('[data-scroll-test] .mantine-ScrollArea-viewport');
  const thumb = (area, axis = 'vertical') =>
    area.parentElement.querySelector(`[data-orientation=${axis}] .mantine-ScrollArea-thumb`);
  // A thumb mounts before Mantine's debounced measurements set its size and opacity.
  const measured = () => {
    const vertical = thumb(viewport(react));
    if (!vertical || getComputedStyle(vertical).opacity !== '1') return false;
    const wide = react.querySelectorAll(
      '.mantine-TableScrollContainer-scrollContainer .mantine-ScrollArea-viewport, ' +
      '.mantine-ResourcesWeekView-resourcesWeekView .mantine-ScrollArea-viewport, ' +
      '[data-resize-month] .mantine-ScrollArea-viewport'
    );
    return Array.from(wide).every(area => area.scrollWidth <= area.clientWidth || thumb(area, 'horizontal'));
  };
  await frames();
  for (let attempt = 0; attempt < 30 && !measured(); attempt++) await tick();
  await frames();
  const errors = [];
  if (!measured()) errors.push('Reference scrollbars did not finish measuring');
  let compared = 0;
  function measureBoth() {
    const expected = react.querySelectorAll('*:not(style)');
    const actual = rust.querySelectorAll('*:not(style)');
    if (expected.length !== actual.length) errors.push(`Elements: ${expected.length} vs ${actual.length}`);
    for (const [i, example] of Array.from(react.children).entries()) {
      const counterparts = rust.children[i]?.querySelectorAll('*:not(style)') ?? [];
      const children = Array.from(example.querySelectorAll('*:not(style)'));
      if (children.length !== counterparts.length) errors.push(`Case ${i + 1} element count: ${children.length} vs ${counterparts.length}`);
      // Table cell dimensions alone do not catch a shifted calendar or a misformatted date.
      if (example.querySelector('[data-calendar], [data-dates-input], .mantine-TimePicker-input, .mantine-MaskedDateInput-input, .mantine-TimeGrid-root')) {
        const content = root => {
          const clone = root.cloneNode(true);
          clone.querySelectorAll('style').forEach(node => node.remove());
          return [clone.textContent, ...Array.from(root.querySelectorAll('input, select'), el => el.value)].join('|');
        };
        const expected = content(example);
        const actual = content(rust.children[i]);
        if (expected !== actual) errors.push(`Case ${i + 1} date or time content: ${expected} vs ${actual}`);
      }
      for (const [j, elem] of children.entries()) {
        if (!counterparts[j]) { errors.push(`Case ${i + 1}: missing ${elem.tagName}`); continue; }
        const a = measure(elem);
        const b = measure(counterparts[j]);
        if (elem.matches('.mantine-SegmentedControl-indicator')) {
          for (const axis of ['top', 'left']) {
            const offset = el => el.getBoundingClientRect()[axis] - el.parentElement.getBoundingClientRect()[axis];
            a[axis] = offset(elem);
            b[axis] = offset(counterparts[j]);
          }
        }
        if (elem.matches('.mantine-MobileMonthView-mobileMonthViewWeekday, .mantine-MobileMonthView-mobileMonthViewDay, .mantine-DayView-currentTimeIndicator')) {
          a.left = elem.getBoundingClientRect().left - example.getBoundingClientRect().left;
          b.left = counterparts[j].getBoundingClientRect().left - rust.children[i].getBoundingClientRect().left;
          a.text = elem.textContent;
          b.text = counterparts[j].textContent;
        }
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
    key, code: key === ' ' ? 'Space' : key, bubbles: true, cancelable: true,
  }));
  const expect = (condition, message) => { if (!condition) errors.push('Rust: ' + message); };
  const find = selector => rust.querySelector(selector);
  const passwordVisibility = async root => {
    const password = root.querySelector('.mantine-PasswordInput-innerInput');
    const toggle = root.querySelector('.mantine-PasswordInput-visibilityToggle');
    password.focus();
    const states = [];
    for (const event of [new MouseEvent('mousedown', { bubbles: true, cancelable: true }),
      new MouseEvent('click', { bubbles: true }), 'Enter', ' ', new Event('touchend', { bubbles: true, cancelable: true })]) {
      if (typeof event === 'string') key(toggle, event);
      else toggle.dispatchEvent(event);
      await tick();
      states.push([password.type, toggle.ariaPressed, document.activeElement === password]);
    }
    password.blur();
    return JSON.stringify(states);
  };
  expect(await passwordVisibility(react) === await passwordVisibility(rust), 'password toggle timing and focus');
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
  const listFor = input => document.getElementById(input.getAttribute('aria-controls'));
  const highlighted = input => document.getElementById(input.getAttribute('aria-activedescendant'))?.textContent;
  key(choice, 'ArrowUp');
  await tick();
  expect(highlighted(choice) === 'A', 'opening Select with arrows highlights the current value');
  key(choice, ' ');
  await tick();
  expect(choice.ariaExpanded === 'false' && choice.value === 'A', 'space closes Select without submitting');
  choice.blur();
  const typeText = (input, value) => {
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value').set.call(input, value);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  };
  const citySelection = async root => {
    const city = root.querySelector('input[name=city]').previousElementSibling.querySelector('input');
    city.scrollIntoView({ block: 'center' });
    city.focus();
    await tick();
    const list = listFor(city);
    const panel = list.parentElement;
    const option = list.querySelector('[role=option]');
    const initial = [city.value, list.querySelectorAll('[role=option]').length,
      list.querySelectorAll('[role=group]').length, getComputedStyle(option).padding,
      Math.round(option.getBoundingClientRect().width), Math.round(panel.getBoundingClientRect().height),
      Math.round(panel.getBoundingClientRect().top - city.getBoundingClientRect().bottom)];
    key(city, 'ArrowDown');
    await tick();
    const next = [highlighted(city), Math.round(list.querySelector('[data-scrollarea-viewport]').scrollTop)];
    typeText(city, 'pa');
    await tick();
    const filtered = listFor(city).textContent;
    city.blur();
    await tick();
    const restored = city.value;
    city.focus();
    await tick();
    city.closest('.mantine-Select-wrapper').querySelector('button').click();
    await tick();
    const cleared = [city.value, city.ariaExpanded, root.querySelector('input[name=city]').value];
    city.blur();
    return [initial, next, filtered, restored, cleared];
  };
  const referenceCity = await citySelection(react);
  const rustCity = await citySelection(rust);
  expect(JSON.stringify(referenceCity) === JSON.stringify(rustCity),
    `searchable Select: ${JSON.stringify(referenceCity)} vs ${JSON.stringify(rustCity)}`);
  const multi = find('.mantine-MultiSelect-inputField');
  multi.focus();
  key(multi, 'Backspace');
  await tick();
  expect(find('.mantine-MultiSelect-root .mantine-Pill-label')?.textContent === 'Baker', 'keep disabled pill');
  multi.blur();
  const auto = find('.mantine-Autocomplete-input');
  auto.focus();
  typeText(auto, 'ru');
  await tick();
  listFor(auto).querySelector('[role=option]').click();
  await tick();
  expect(auto.value === 'Rust', 'Autocomplete commits the option label');
  auto.click();
  await tick();
  expect(listFor(auto)?.textContent === 'Rust', 'Autocomplete filters by its value when reopened');
  typeText(auto, 'none');
  await tick();
  expect(!listFor(auto)?.getBoundingClientRect().height, 'hide empty suggestions without a message');
  auto.blur();
  const pasteInto=(el,text)=>{
    const clipboardData=new DataTransfer();
    clipboardData.setData('text/plain',text);
    el.dispatchEvent(new ClipboardEvent('paste',{bubbles:true,cancelable:true,clipboardData}));
  };
  const tags = find('.mantine-TagsInput-inputField');
  tags.focus();
  typeText(tags, 're');
  await tick();
  pasteInto(tags, 'd,green,RED,blue');
  await tick();
  const tagValues = () => Array.from(rust.querySelectorAll('.mantine-TagsInput-root .mantine-Pill-label'), el => el.textContent);
  expect(tags.value === '' && tagValues().join() === 'red,green,blue', 'paste complete tags and drop duplicates');
  key(tags, 'Backspace');
  await tick();
  expect(tagValues().join() === 'red,green', 'remove last tag');
  typeText(tags, ' yellow ');
  key(tags, ',');
  await tick();
  typeText(tags, 'orange');
  key(tags, 'Enter');
  await tick();
  expect(tagValues().join() === 'red,green,yellow,orange' && !tags.value, 'commit tags by delimiter and Enter');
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
  const write = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set;
  for (const selector of ['[data-autosize-test] textarea', 'textarea[data-no-overflow]']) {
    const messages = [react, rust].map(root => root.querySelector(selector));
    for (const lines of [5, 6, 20, 1]) {
      for (const input of messages) {
        write.call(input, Array(lines).fill('hello').join('\n'));
        input.dispatchEvent(new Event('input', { bubbles: true }));
      }
      await tick();
      const [referenceHeight, height] = messages.map(input => input.getBoundingClientRect().height);
      expect(Math.abs(height - referenceHeight) <= 0.1,
        `${selector} ${lines} lines: ${referenceHeight} vs ${height}`);
    }
  }
  const files = find('.mantine-FileInput-root').previousElementSibling;
  const transfer = new DataTransfer();
  transfer.items.add(new File(['x'], 'sample.txt'));
  files.files = transfer.files;
  files.dispatchEvent(new Event('change', { bubbles: true }));
  const masked = find('.mantine-MaskInput-input');
  typeText(masked, '12XYZ');
  const pin = rust.querySelectorAll('.mantine-PinInput-input');
  typeText(pin[0], '4567');
  await tick();
  expect(masked.value === '12-XYZ', 'mask formats pasted values');
  expect(find('.mantine-FileInput-input').textContent === 'sample.txt', 'file input names');
  expect([...pin].map(el => el.value).join('') === '4567' && document.activeElement === pin[3], 'paste PIN');
  typeText(pin[3], '');
  await tick();
  key(pin[3], 'Backspace');
  await tick();
  expect(pin[2].value === '' && document.activeElement === pin[2], 'backspace moves to previous PIN field');
  const phone = find('.mantine-PhoneInput-input');
  typeText(phone, '+819012345678');
  await tick();
  expect(phone.value === '+81 90 1234 5678', 'detect international phone numbers');
  const countries = find('.mantine-PhoneInput-countryButton');
  countries.click();
  await tick();
  const filter = find('.mantine-Combobox-search');
  typeText(filter, 'united kingdom');
  await tick();
  key(filter, 'ArrowDown');
  await tick();
  key(filter, 'Enter');
  await tick();
  expect(countries.ariaLabel === 'United Kingdom' && phone.value.startsWith('+44 ') && countries.ariaExpanded === 'false', 'search and select a country');
  key(find('.mantine-HueSlider-slider'), 'ArrowRight');
  key(find('.mantine-AlphaSlider-slider'), 'ArrowLeft');
  key(find('.mantine-ColorWheel-thumb'), 'Home');
  key(find('.mantine-ColorWheel-thumb'), 'ArrowLeft');
  find('.mantine-ColorPicker-swatch').click();
  await tick();
  expect(find('.mantine-HueSlider-slider').ariaValueNow === '138', 'hue slider step');
  expect(find('.mantine-AlphaSlider-slider').ariaValueNow === '0.35', 'alpha slider step');
  expect(find('.mantine-ColorWheel-thumb').ariaValueNow === '359', 'color wheel wraps');
  expect(find('.mantine-ColorPicker-saturation').ariaValueText === 'rgba(255, 0, 0, 1)', 'swatch updates picker');
  const color = find('.mantine-ColorInput-input');
  color.focus();
  await tick();
  expect(color.ariaExpanded === 'true' && find('.mantine-ColorInput-dropdown')?.getBoundingClientRect().height > 100, 'open color picker');
  typeText(color, 'invalid');
  await tick();
  color.blur();
  await tick();
  expect(color.value === '#228be6' && color.ariaExpanded === 'false', 'restore invalid color on blur');
  const carousel = find('.mantine-Carousel-root');
  carousel.querySelector('[aria-label="Next slide"]').click();
  await tick();
  expect(carousel.querySelector('[role=status]').textContent === 'Slide 2 of 3', 'next carousel slide');
  key(carousel, 'End');
  await tick();
  expect(carousel.querySelector('[aria-label="Next slide"]').ariaDisabled === 'true', 'carousel last slide');
  const pointer = (node, type, clientY, clientX = 0) => node.dispatchEvent(new PointerEvent(type, {
    pointerId: 1, pointerType: 'mouse', isPrimary: true, button: 0, clientX, clientY, bubbles: true, cancelable: true,
  }));
  const slider = find('.mantine-Slider-trackContainer');
  const track = slider.getBoundingClientRect();
  pointer(slider, 'pointerdown', track.top + 1, track.left + track.width / 4);
  pointer(slider, 'pointerup', track.top + 1, track.left + track.width / 4);
  await tick();
  expect(find('.mantine-Slider-thumb').ariaValueNow === '25' && !find('.mantine-Slider-label'),
    'the full slider track is interactive without leaving a stuck label');
  key(document.activeElement, 'ArrowRight');
  await tick();
  expect(document.activeElement === find('.mantine-Slider-thumb') && document.activeElement.ariaValueNow === '26',
    'keyboard input after clicking the slider focuses its thumb');
  const compareSlider = find('.mantine-CompareSlider-root');
  const handle = compareSlider.querySelector('[role=slider]');
  const splitter = compareSlider.getBoundingClientRect();
  pointer(compareSlider, 'pointerdown', splitter.top + 1, splitter.left + splitter.width * 0.323);
  await tick();
  expect(document.activeElement === handle && handle.ariaValueNow === '32' &&
    compareSlider.style.getPropertyValue('--compare-transition-duration') === '0ms', 'comparison handle follows the pointer without a transition');
  pointer(compareSlider, 'pointerup', splitter.top + 1, splitter.left + splitter.width * 0.323);
  key(handle, 'ArrowRight');
  await tick();
  const split = parseFloat(compareSlider.style.getPropertyValue('--compare-position'));
  expect(Math.abs(split - 37.3) < 0.01 && handle.ariaValueText === '37%' &&
    compareSlider.style.getPropertyValue('--compare-transition-duration') === '120ms', 'keyboard step preserves fractional comparison position');
  const viewports = [viewport(react), viewport(rust)];
  for (const area of viewports) area.scrollTop = area.scrollHeight;
  await frames();
  const thumbEnd = area => area.getBoundingClientRect().bottom - thumb(area).getBoundingClientRect().bottom;
  const [referenceEnd, rustEnd] = viewports.map(thumbEnd);
  expect(viewports[1].scrollTop > 0 && Math.abs(referenceEnd - rustEnd) <= 0.1,
    `scroll thumb at bottom: ${referenceEnd} vs ${rustEnd}`);
  const [referenceScroll, rustScroll] = viewports.map(area => {
    const handle = thumb(area);
    const start = handle.getBoundingClientRect().top + 3.25;
    pointer(handle, 'pointerdown', start);
    pointer(handle, 'pointermove', start - 14.75);
    pointer(handle, 'pointerup', start - 14.75);
    pointer(handle, 'lostpointercapture', start - 14.75);
    return area.scrollTop;
  });
  expect(referenceScroll > 0 && referenceScroll < viewports[0].scrollHeight - viewports[0].clientHeight &&
    Math.abs(referenceScroll - rustScroll) <= 0.1, `scroll thumb drag: ${referenceScroll} vs ${rustScroll}`);
  function scrollToWorkshop(root) {
    const week = root.querySelector('.mantine-ResourcesWeekView-resourcesWeekView');
    const area = week.querySelector('.mantine-ScrollArea-viewport');
    const bar = week.querySelector('.mantine-ResourcesWeekView-resourcesWeekViewAllDayEvent');
    area.scrollLeft = bar.getBoundingClientRect().left - area.getBoundingClientRect().left;
    return () => {
      const range = document.createRange();
      range.selectNodeContents(bar.querySelector('.mantine-ScheduleEvent-eventInner'));
      return range.getBoundingClientRect().left - area.getBoundingClientRect().left;
    };
  }
  const positions = [react, rust].map(scrollToWorkshop);
  await frames();
  expect(positions[0]() > 0 && Math.abs(positions[0]() - positions[1]()) <= 0.1, 'all-day label stays beside the group and resource labels');
  async function dragAppointment(root) {
    const grid = root.querySelector('.mantine-DayView-dayViewTimeSlots');
    const slots = grid.querySelectorAll('button.mantine-DayView-dayViewSlot');
    const event = Array.from(grid.querySelectorAll('button')).find(el => el.textContent === 'Review');
    const dataTransfer = new DataTransfer();
    const fire = (node, type) => {
      const { left, top } = node.getBoundingClientRect();
      node.dispatchEvent(new DragEvent(type, { dataTransfer, clientX: left + 20, clientY: top + 6, bubbles: true, cancelable: true }));
    };
    const preview = () => grid.querySelector('.mantine-DayView-dayViewDragPreview');
    const samples = [];
    fire(event, 'dragstart');
    await tick();
    for (const i of [6, 14]) {
      fire(slots[i], 'dragover');
      await tick();
      const el = preview();
      const box = el.getBoundingClientRect();
      samples.push([el.hasAttribute('data-invalid'), Math.round(box.top - grid.getBoundingClientRect().top),
        Math.round(box.height), getComputedStyle(el).backgroundColor, !!grid.querySelector('[data-drop-target]')]);
    }
    fire(event, 'dragend');
    await tick();
    if (preview()) errors.push(root.id + ': drag preview persisted after dragend');
    return samples;
  }
  const [blocked, allowed] = await dragAppointment(react);
  const previews = await dragAppointment(rust);
  expect(blocked[0] && !allowed[0] && JSON.stringify(previews) === JSON.stringify([blocked, allowed]),
    'schedule preview placement, duration and overlap: ' + JSON.stringify(previews));
  async function resizeAppointment(root) {
    const grid = root.querySelector('.mantine-DayView-dayViewTimeSlots');
    const event = grid.querySelector('[data-event-id="a"]');
    const handle = event.querySelector('[data-edge="bottom"]');
    const initial = event.getBoundingClientRect();
    const samples = [];
    pointer(handle, 'pointerdown', initial.bottom);
    await tick();
    for (const y of [initial.top, grid.getBoundingClientRect().bottom + 100]) {
      pointer(document, 'pointermove', y);
      await tick();
      samples.push([event.hasAttribute('data-invalid'), Math.round(event.getBoundingClientRect().height)]);
    }
    pointer(document, 'pointerup', initial.bottom);
    await tick();
    expect(!event.hasAttribute('data-resizing') && !event.hasAttribute('data-invalid') &&
      event.getBoundingClientRect().height === initial.height, root.id + ': rejected resize must restore the event');
    return samples;
  }
  const expectedResize = await resizeAppointment(react);
  const actualResize = await resizeAppointment(rust);
  expect(!actualResize[0][0] && actualResize[1][0] && JSON.stringify(actualResize) === JSON.stringify(expectedResize),
    'schedule resize limits and overlap: ' + JSON.stringify({ expectedResize, actualResize }));
  async function resizeByDay(root) {
    const bar = () => root.querySelector('[data-resize-month] [data-event-id="a"]').parentElement;
    const handle = () => bar().querySelector('[data-edge="end"]');
    const initial = bar().getBoundingClientRect();
    const end = initial.right + initial.width / 2;
    pointer(handle(), 'pointerdown', initial.top + 10, initial.right);
    await tick();
    pointer(document, 'pointermove', initial.top + 10, end);
    await tick();
    const preview = bar().getBoundingClientRect().width;
    const active = handle().hasAttribute('data-active');
    pointer(document, 'pointerup', initial.top + 10, end);
    await tick();
    const final = bar().getBoundingClientRect().width;
    expect(active && !handle().hasAttribute('data-active') && preview > initial.width && Math.abs(preview - final) <= 0.1,
      root.id + ': commit the resized month event and clear its active handle');
    return final;
  }
  const days = await resizeByDay(react);
  expect(Math.abs(days - await resizeByDay(rust)) <= 0.1, 'month view resizes a timed event by whole days');
  const tilt = find('.mantine-Tilt-root');
  const tiltBox = tilt.getBoundingClientRect();
  tilt.dispatchEvent(new PointerEvent('pointermove', { clientX: tiltBox.right, clientY: tiltBox.top, bubbles: true }));
  await tick();
  if (!matchMedia('(prefers-reduced-motion: reduce)').matches)
    expect(!find('.mantine-Tilt-content').style.transform.includes('rotateX(0deg)'), 'tilt movement');
  tilt.dispatchEvent(new PointerEvent('pointerleave'));
  const overflow = find('.mantine-OverflowList-root');
  overflow.style.width = '60px';
  await frames();
  await tick();
  expect(overflow.querySelector('button')?.textContent !== '1', 'reduce visible items on resize');
  overflow.style.removeProperty('width');
  const separator = find('.mantine-Splitter-handle');
  key(separator, 'ArrowRight');
  await tick();
  expect(separator.ariaValueNow === '41', 'splitter changes adjacent panes');
  key(separator, 'Home');
  await tick();
  expect(separator.ariaValueNow === '20', 'splitter respects pane minimum');
  const resize = find('[data-resize-handle]');
  key(resize, 'ArrowRight');
  await tick();
  expect(Math.abs(find('.mantine-FloatingWindow-root').getBoundingClientRect().width - 210) < 1, 'resize floating window');
  const treeSelect = find('.mantine-TreeSelect-input');
  treeSelect.click();
  await tick();
  key(treeSelect, 'ArrowDown');
  await tick();
  key(treeSelect, 'ArrowRight');
  await tick();
  expect(rust.querySelectorAll('.mantine-TreeSelect-option').length === 3, 'expand nested choices');
  key(treeSelect, 'End');
  key(treeSelect, 'Enter');
  await tick();
  expect(treeSelect.value === 'Owl' && treeSelect.ariaExpanded === 'false', 'select nested option');
  const cascader = find('.mantine-Cascader-input');
  cascader.click();
  await tick();
  find('.mantine-Cascader-columnOption').click();
  await tick();
  find('.mantine-Cascader-column:last-child .mantine-Cascader-columnOption').click();
  await tick();
  expect(cascader.value === 'Animals / Lynx' && cascader.ariaExpanded === 'false', 'select by path');
  const chat = find('.mantine-Mentions-field');
  expect(chat.value === 'Hello Ada', 'mentions render display text');
  chat.focus();
  typeText(chat, 'Hello Ada @Al');
  await tick();
  expect(find('.mantine-Combobox-options [role=option]')?.textContent === 'Alice', 'filter mention suggestions');
  key(chat, 'Enter');
  await tick();
  expect(chat.value === 'Hello Ada Alice' && find('input[name=chat]').value === 'Hello @[Ada](1) @[Alice](2)', 'serialize inserted mention');
  chat.blur();
  find('#start-tour').click();
  await tick();
  const tip = () => find('.mantine-Tour-tooltip');
  expect(tip()?.textContent.includes('1 of 2') && tip().hasAttribute('data-centered'), 'open centered tour step');
  tip().querySelector('button:last-child.mantine-Button-root').click();
  await tick();
  expect(tip()?.textContent.includes('Last step') && !tip().hasAttribute('data-centered'), 'target second step');
  key(tip(), 'ArrowLeft');
  await tick();
  expect(tip()?.textContent.includes('Welcome'), 'return to previous step');
  key(tip(), 'Escape');
  await tick();
  expect(!tip(), 'escape closes active tour');
  chat.focus();
  chat.setSelectionRange(10, 15);
  const copied = new DataTransfer();
  const clipboard = type => chat.dispatchEvent(new ClipboardEvent(type, { bubbles: true, cancelable: true, clipboardData: copied }));
  clipboard('cut');
  await tick();
  expect(copied.getData('text/plain') === 'Alice' && chat.value === 'Hello Ada ', 'cut a whole mention');
  clipboard('paste');
  await tick();
  expect(find('input[name=chat]').value === 'Hello @[Ada](1) @[Alice](2)', 'paste retains mention id');
  chat.blur();
  const toggles = Array.from(rust.querySelectorAll('.mantine-Toolbar-group [aria-pressed]')).slice(-2);
  toggles[0].click();
  toggles[1].click();
  await tick();
  expect(toggles[0].ariaPressed === 'false' && toggles[1].ariaPressed === 'true', 'exclusive toggle group');
  const actions = selector => document.querySelector('#actions ' + selector);
  Array.from(document.querySelectorAll('#actions button')).find(el => el.textContent === 'First modal').click();
  await tick();
  const parent = actions('dialog:modal');
  expect(document.getElementById(parent.getAttribute('aria-labelledby')).textContent === 'Tasks', 'compound modal title');
  parent.querySelector('.mantine-Modal-body button').click();
  await tick();
  expect(parent.querySelector('section').inert && document.querySelectorAll('dialog:modal').length === 2, 'modal stack blocks the lower layer');
  actions('dialog:modal + dialog:modal button').click();
  await tick();
  expect(!parent.querySelector('section').inert && parent.open, 'restore lower layer');
  parent.querySelector('button').click();
  await tick();
  const file = actions('[data-menubar-target]');
  key(file, 'ArrowDown');
  await tick();
  const openItem = actions('[role=menu] [role=menuitem]');
  key(openItem, 'ArrowRight');
  await tick();
  const recentItem = actions('[role=menu] [role=menu] [role=menuitem]');
  expect(recentItem?.textContent === 'Recent' && document.activeElement === recentItem, 'submenu opens and owns keyboard focus');
  key(recentItem, 'ArrowLeft');
  await tick();
  expect(openItem.ariaExpanded === 'false' && document.activeElement === openItem, 'submenu returns focus');
  key(openItem, 'ArrowRight');
  await tick();
  actions('[role=menu] [role=menu] [role=menuitem]').click();
  await tick();
  expect(!actions('[role=menu]') && file.ariaExpanded === 'false', 'choosing a nested item closes the menu tree');
  key(file,'ArrowRight');
  await tick();
  expect(document.activeElement.textContent === 'Edit', 'menubar arrow navigation');
  key(document.activeElement, 'ArrowDown');
  await tick();
  const option = actions('[role=menuitemcheckbox]');
  option.click();
  await tick();
  expect(option.ariaChecked === 'true', 'checkbox group selection');
  key(option, 'Escape');
  await tick();
  actions('#custom-context').dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 50, clientY: 80 }));
  await tick();
  expect(actions('[role=menu]')?.textContent === 'Command', 'context menu opens at the pointer');
  actions('[role=menu] button').click();
  await tick();
  const zone=find('.mantine-Dropzone-root');
  const inbound=new DataTransfer();
  inbound.items.add(new File(['ok'], 'icon.png', { type: 'image/png' }));
  const dragDrop=type=>zone.dispatchEvent(new DragEvent(type, {bubbles:true, cancelable:true, dataTransfer:inbound}));
  dragDrop('dragenter');
  await tick();
  expect(zone.dataset.accept && zone.textContent === 'Drop', 'drag preview for accepted MIME');
  dragDrop('dragleave');
  inbound.items.add(new File(['too long'], 'badge.png', {type:'image/png'}));
  inbound.items.add(new File(['hi'], 'sample.txt', {type:'text/plain'}));
  dragDrop('dragenter');
  await tick();
  expect(zone.dataset.reject && zone.textContent === 'Reject', 'drag preview for invalid file');
  dragDrop('drop');
  await tick();
  expect(zone.dataset.idle && find('#drops').textContent === '1/2', 'drop splits accepted and rejected files');
  const loadingBar = find('.mantine-NavigationProgress-root');
  find('#start-progress').click();
  await tick();
  expect(loadingBar.dataset.mounted && +loadingBar.firstElementChild.ariaValueNow >= 34, 'navigation progress starts');
  find('#end-progress').click();
  await tick();
  expect(loadingBar.firstElementChild.ariaValueNow === '100', 'navigation completes');
  find('#start-progress').click();
  await new Promise(resolve=>setTimeout(resolve,240));
  expect(loadingBar.dataset.mounted && +loadingBar.firstElementChild.ariaValueNow > 0, 'restart cancels delayed reset');
  find('#end-progress').click();
  const notification = () => find('.mantine-Notifications-notification');
  actions('#queue-notices').click();
  await tick();
  expect(notification()?.textContent === 'important' && rust.querySelectorAll('[data-notification-id]').length === 1, 'priority and queue limit');
  notification().querySelector('button').click();
  await tick();
  expect(notification()?.textContent === 'waiting', 'dequeue unique id');
  actions('#edit-notice').click();
  await tick();
  expect(notification()?.textContent === 'updated', 'update existing notice');
  notification().dispatchEvent(new WheelEvent('wheel', {deltaX:350, bubbles:true, cancelable:true}));
  await tick();
  expect(!notification(), 'horizontal scroll dismisses notification');
  actions('#short-notice').click();
  await tick();
  expect(notification()?.querySelector('.mantine-Notifications-progress'), 'timed notification shows progress');
  notification().dispatchEvent(new PointerEvent('pointerenter'));
  await new Promise(resolve => setTimeout(resolve, 250));
  expect(notification()?.textContent === 'timeout', 'hover pauses timeout');
  notification()?.dispatchEvent(new PointerEvent('pointerleave'));
  await new Promise(resolve => setTimeout(resolve, 240));
  expect(!notification(), 'timeout restarts after leaving');
  actions('#confirm-modal').click();
  await tick();
  actions('dialog:modal .mantine-Modal-body button').click();
  await tick();
  expect(actions('#decision').textContent === 'no' && !actions('dialog:modal'), 'cancel confirmation');
  actions('#confirm-modal').click();
  await tick();
  actions('dialog:modal .mantine-Modal-body button:last-child').click();
  await tick();
  expect(actions('#decision').textContent === 'yes' && !actions('dialog:modal'), 'accept confirmation');
  actions('#open-search').click();
  await tick();
  const paletteSearch=actions('dialog:modal .mantine-Spotlight-search');
  expect(paletteSearch && document.activeElement===paletteSearch, 'focus spotlight search on open');
  typeText(paletteSearch,'notes');
  await tick();
  expect(actions('[data-action][data-selected]')?.textContent==='Notes' && actions('.mantine-Spotlight-action mark'), 'label ranks above description and highlights query');
  key(paletteSearch,'ArrowUp');
  await tick();
  expect(actions('[data-action][data-selected]')?.textContent.includes('Home'), 'wrap to last action');
  typeText(paletteSearch,'memo');
  await tick();
  key(paletteSearch,'Enter');
  await tick();
  expect(actions('#command').textContent === 'notes' && !actions('dialog:modal'), 'trigger by keyword and close');
  actions('#open-search').click();
  await tick();
  expect(paletteSearch.value === '', 'reset query on close');
  typeText(paletteSearch,'miss');
  await tick();
  expect(actions('.mantine-Spotlight-empty')?.textContent === 'Nothing found', 'no search results');
  actions('dialog:modal').dispatchEvent(new Event('cancel',{cancelable:true}));
  await tick();
  const picker=find('.mantine-EmojiPicker-root');
  const grid=picker.querySelector('[role=grid]');
  grid.focus();
  key(grid,'ArrowRight');
  await tick();
  expect(picker.querySelector('.mantine-EmojiPicker-previewName')?.textContent === 'Dog', 'move emoji focus');
  expect(document.getElementById(grid.getAttribute('aria-activedescendant'))?.ariaLabel === 'Dog', 'grid active descendant');
  picker.querySelector('[aria-label="Skin tone"]').click();
  await tick();
  picker.querySelector('[aria-label="Dark skin tone"]').click();
  await tick();
  expect(picker.querySelector('[aria-label="Skin tone"]').textContent === '👋🏿', 'change tone');
  const emojiInput = find('.mantine-EmojiPickerInput-input');
  emojiInput.click();
  await tick();
  const emojiSearch=find('.mantine-EmojiPickerInput-dropdown [role=searchbox]');
  typeText(emojiSearch,'hou');
  await tick();
  key(emojiSearch,'Enter');
  await tick();
  expect(emojiInput.textContent.includes('Dog') && emojiInput.ariaExpanded==='false', 'select emoji by keyword');
  find('[aria-label="Clear emoji"]').click();
  await tick();
  expect(emojiInput.textContent==='Pick' && document.activeElement===emojiInput, 'clear emoji and return focus');
  const galleryTrigger=document.getElementById('gallery-open');
  galleryTrigger.focus();
  galleryTrigger.click();
  await tick(); await tick();
  const gallery=document.querySelector('[role=dialog][aria-label="Gallery"]');
  const activePhoto=()=>gallery.querySelector('[data-lightbox-slide]:not([inert])');
  const thumbnails=()=>gallery.querySelector('[data-lightbox-thumbnails]');
  expect(gallery?.contains(document.activeElement) && activePhoto().ariaLabel==='Slide 1 of 3','lightbox initial focus and active slide');
  expect(gallery.querySelector('[aria-label="Previous slide"]').ariaDisabled==='true' && gallery.querySelector('[role=status]').textContent.endsWith('First'),'lightbox boundary and announcement');
  key(gallery,'ArrowRight');
  await tick();
  const photo=activePhoto();
  expect(photo.querySelector('img')?.alt==='Second' && gallery.textContent.includes('Two') && gallery.querySelector('a[download]'),'lightbox image, caption and download');
  expect(Math.abs(photo.getBoundingClientRect().left-gallery.getBoundingClientRect().left)<1,'lightbox carousel position');
  key(gallery,'z'); await tick();
  key(gallery,'ArrowLeft'); await tick();
  expect(activePhoto()===photo && photo.querySelector('[data-zoomed]'),'lightbox pan without slide change');
  key(gallery,'z'); await tick();
  gallery.querySelector('[aria-label="Next slide"]').click(); await tick();
  const notes=activePhoto().querySelector('input');
  notes.focus(); key(notes,'ArrowLeft'); await tick();
  expect(activePhoto().contains(notes) && !gallery.querySelector('a[download]'),'custom slide consumes arrow keys');
  const firstThumbnail=thumbnails().querySelector('button');
  firstThumbnail.focus(); firstThumbnail.click(); await tick();
  expect(activePhoto().ariaLabel==='Slide 1 of 3' && firstThumbnail.ariaCurrent==='true','lightbox thumbnail navigation');
  key(firstThumbnail,'t'); await tick();
  expect(!thumbnails() && document.activeElement===gallery,'hide thumbnails without losing focus');
  key(gallery,'Escape'); await tick();
  expect(!gallery.isConnected && document.activeElement===galleryTrigger,'lightbox escape and return focus');
  galleryTrigger.click(); await tick(); await tick();
  const reopened=document.querySelector('[data-lightbox-open]');
  expect(reopened?.querySelector('[data-lightbox-thumbnails]'),'lightbox thumbnails reset');
  const swipePhoto=reopened.querySelector('[data-lightbox-slide]');
  for(const [type,clientY] of [['pointerdown',100],['pointerup',220]]) swipePhoto.dispatchEvent(new PointerEvent(type,{pointerType:'touch',pointerId:7,isPrimary:true,clientX:100,clientY,bubbles:true}));
  await tick();
  expect(!reopened.isConnected,'lightbox swipe down');
  const expandCode=find('[aria-label="Expand code"]');
  const source=expandCode.closest('.mantine-CodeHighlight-codeHighlight');
  expect(source.querySelector('[data-collapsed]'),'collapsed code');
  expandCode.click(); await tick();
  expect(expandCode.ariaLabel==='Collapse code'&&!source.querySelector('[data-collapsed]'),'expand source');
  expandCode.click(); await tick();
  source.querySelector('.mantine-CodeHighlight-showCodeButton').click(); await tick();
  expect(!source.querySelector('[data-collapsed]'),'show full code');
  const codeTabs=find('.mantine-CodeHighlightTabs-root');
  codeTabs.querySelectorAll('.mantine-CodeHighlightTabs-file')[1].click(); await tick();
  expect(codeTabs.querySelector('[data-active]').textContent==='test.rs'&&codeTabs.querySelector('code').textContent==='assert!(true);','choose file');
  const diffRoot=find('.mantine-Diff-root');
  expect(diffRoot.querySelector('mark').textContent==='1'&&diffRoot.querySelectorAll('mark')[1].textContent==='2','inline diff');
  diffRoot.querySelector('button').click(); await frames();
  expect(document.activeElement===diffRoot.querySelector('[data-section]')&&document.activeElement.textContent.includes('a'),'diff expands and restores focus');
  const jsonRoot=find('[data-jv-root]');
  const entries=()=>jsonRoot.querySelectorAll('[data-jv-node]');
  const treeCount=()=>jsonRoot.querySelector('.mantine-JsonViewer-lineNumbers').childElementCount;
  expect(entries().length===4&&treeCount()===5,'default JSON expansion');
  const arrayNode=entries()[2];
  arrayNode.focus();
  key(arrayNode,'ArrowRight'); await tick();
  expect(arrayNode.ariaExpanded==='true' && entries().length===6 && treeCount()===8,'expand JSON array');
  key(arrayNode,'ArrowRight'); await tick();
  expect(document.activeElement===entries()[3],'JSON focus first child');
  key(document.activeElement,'ArrowDown');
  expect(document.activeElement===entries()[4],'JSON sibling navigation');
  key(document.activeElement,'ArrowLeft');
  expect(document.activeElement===arrayNode,'JSON parent navigation');
  const expanders=jsonRoot.querySelectorAll('.mantine-JsonViewer-control');
  expanders[0].click(); await tick();
  expect(entries().length===7 && jsonRoot.textContent.includes('enabled'),'expand all JSON');
  expanders[1].click(); await tick();
  expect(entries().length===4 && treeCount()===5,'collapse JSON');
  const shortString=find('[data-jv-root] [data-clickable].mantine-JsonViewer-ellipsis');
  expect(shortString.previousElementSibling.textContent==='"A..."','JSON truncation at Unicode boundary');
  shortString.click(); await tick();
  expect(shortString.previousElementSibling.textContent==='"A😀Z"' && shortString.ariaExpanded==='true','expand JSON string');
  const groupRow=shortString.closest('[data-jv-root]').querySelector('[aria-level="3"]');
  groupRow.click(); await tick();
  expect(groupRow.ariaExpanded==='true'&&groupRow.parentElement.querySelectorAll('[aria-level="4"]').length===2,'expand array chunk');
  const datePanel=find('.mantine-DatePicker-calendar');
  const dateButton=(root,iso)=>root.querySelector('[data-date="'+iso+'"]:not([data-outside])');
  const dateActive=(root)=>[...root.querySelectorAll('button[data-selected]:not([data-outside])')].map(el=>el.dataset.date);
  expect(datePanel.querySelector('[data-direction=previous]').disabled && dateActive(datePanel).join()==='2024-02-08,2024-02-14','date range and calendar lower boundary');
  dateButton(datePanel,'2024-02-21').click(); await tick();
  dateButton(datePanel,'2024-02-18').dispatchEvent(new MouseEvent('mouseenter'));
  await tick();
  expect(dateButton(datePanel,'2024-02-19').hasAttribute('data-in-range'),'calendar hover preview');
  dateButton(datePanel,'2024-02-18').click(); await tick();
  expect(dateActive(datePanel).join()==='2024-02-18,2024-02-21' && dateButton(datePanel,'2024-02-18').hasAttribute('data-first-in-range'),'calendar sorts range');
  const leap=dateButton(datePanel,'2024-02-29');
  leap.focus(); key(leap,'ArrowRight'); await frames();
  expect(document.activeElement===dateButton(datePanel,'2024-03-01')&&datePanel.querySelector('[data-direction=next]').disabled,'date keyboard navigation across months');
  key(document.activeElement,'y'); await frames();
  expect(datePanel.querySelector('[data-year-level]')&&document.activeElement.textContent==='Mar','calendar year level focus');
  datePanel.querySelector('[data-level-control]').click(); await frames();
  expect(datePanel.querySelector('[data-decade-level]')&&document.activeElement.textContent==='2024','calendar decade level focus');
  datePanel.querySelector('[data-selected],button[data-date]:not(:disabled)').click(); await tick();
  dateButton(datePanel,'2024-02-01').click(); await tick(); await tick();
  expect(datePanel.querySelector('[data-month-level]')&&dateButton(datePanel,'2024-02-29'),'calendar level drill down');
  const choiceMonths=find('.mantine-MonthPicker-calendar');
  dateButton(choiceMonths,'2024-04-01').click(); await tick();
  expect(dateActive(choiceMonths).join()==='2024-02-01','multiple month deselection');
  const weeks=find('.mantine-WeekPicker-calendar');
  dateButton(weeks,'2024-02-22').click(); await tick();
  expect(weeks.querySelector('button[data-week-control][data-selected]')?.dataset.date==='2024-02-19' && weeks.querySelectorAll('button[data-selected]:not([data-week-control])').length===7,'week selection normalizes to first day');
  const nativeMonth=find('.mantine-Calendar-calendar select[data-select=month]');
  nativeMonth.value='10'; nativeMonth.dispatchEvent(new Event('change',{bubbles:true})); await tick();
  expect(find('.mantine-Calendar-calendar [data-date="2024-11-20"]'),'native month selection');
  const calendarPreset=find('.mantine-DatePicker-presetButton');
  calendarPreset.click(); await tick();
  expect(dateActive(calendarPreset.closest('.mantine-DatePicker-datePickerRoot')).join()==='2024-02-29','calendar preset selection');
  const nativeTime=find('.mantine-TimeInput-input');
  nativeTime.focus(); typeText(nativeTime,'05:10:23'); nativeTime.blur(); await tick();
  expect(nativeTime.value==='08:45:00','time input lower clamp');
  nativeTime.focus(); typeText(nativeTime,'18:00:05'); nativeTime.blur(); await tick();
  expect(nativeTime.value==='18:00:00','time input upper clamp');
  const timeGrid=[...rust.querySelectorAll('.mantine-TimeGrid-control')];
  expect(timeGrid[0].disabled&&timeGrid[2].ariaPressed==='true','time grid disabled and selected');
  timeGrid[2].click(); await tick();
  expect(timeGrid.every(el=>el.ariaPressed==='false'),'time grid deselect');
  const spinFields=root=>[...root.querySelectorAll('[data-spin]')];
  const spinValue=root=>root.querySelector('input[type=hidden]').value;
  const [clock,clockSelect,duration]=rust.querySelectorAll('.mantine-TimePicker-input');
  const [hour,minute,second,meridiem]=spinFields(clock);
  expect(hour.value==='03' && meridiem.value==='PM' && spinValue(clock)==='15:34:22','12 hour fields with seconds');
  hour.focus(); await tick(); await tick();
  key(hour,'ArrowRight'); key(minute,'ArrowUp'); await tick();
  expect(document.activeElement===minute && spinValue(clock)==='15:39:22','time field focus and minute step');
  const clockLists=[...rust.querySelectorAll('.mantine-TimePicker-controlsList')];
  expect(clockLists.length===4 && clockLists[1].querySelectorAll('button').length===12,'time dropdown columns and steps');
  clockLists[1]?.querySelector('button[data-value="55"]')?.click(); await tick();
  expect(spinValue(clock)==='15:55:22','minute dropdown selection');
  key(minute,'ArrowRight'); key(second,'ArrowRight'); key(meridiem,'a'); await tick();
  expect(spinValue(clock)==='03:55:22','am pm shortcut');
  pasteInto(hour,'12:04:09 AM'); await tick();
  expect(spinValue(clock)==='00:04:09' && hour.value==='12','pasted midnight');
  key(hour,'Escape'); await tick();
  expect(!find('.mantine-TimePicker-controlsList'),'dismiss time dropdown');
  clock.closest('.mantine-TimePicker-wrapper').querySelector('button').click(); await tick();
  expect(spinValue(clock)==='' && spinFields(clock).every(el=>el.value===''),'clear time');
  const ampmSelect=clockSelect.querySelector('select');
  ampmSelect.value='PM'; ampmSelect.dispatchEvent(new Event('change',{bubbles:true})); await tick();
  expect(spinValue(clockSelect)==='17:45','12 hour native meridiem control');
  key(spinFields(duration)[0],'ArrowUp'); await tick();
  expect(spinValue(duration)==='126:30','duration exceeds 24 hours');
  const [maskedCalendar,ordered]=rust.querySelectorAll('.mantine-MaskedDateInput-input');
  const [mdDay,mdMonth,mdYear]=spinFields(maskedCalendar);
  mdDay.focus(); await frames();
  expect(mdDay.ariaValueMax==='29'&&spinValue(maskedCalendar)==='2024-02-29 07:32:10','leap day limit in date fields');
  mdYear.focus(); typeText(mdYear,'2023'); await frames();
  expect(mdDay.value==='28'&&spinValue(maskedCalendar)==='2023-02-28 07:32:10','leap day follows changed year');
  mdDay.focus(); typeText(mdDay,'29'); await tick();
  expect(mdDay.ariaInvalid==='true'&&mdDay.ariaValueMax==='28'&&spinValue(maskedCalendar)==='','invalid date does not submit a rolled-over day');
  pasteInto(mdDay,'28/02/2024 11:24:55'); await tick();
  expect(spinValue(maskedCalendar)==='2024-02-28 11:24:55','paste date and time');
  const maskedPanel=find('.mantine-MaskedDateInput-dropdown');
  expect(maskedPanel && dateButton(maskedPanel,'2024-02-29'),'masked calendar follows typed date');
  if(maskedPanel)dateButton(maskedPanel,'2024-02-29')?.click();
  await tick();
  expect(spinValue(maskedCalendar)==='2024-02-29 11:24:55'&&!find('.mantine-MaskedDateInput-dropdown'),'pick a date without losing the time');
  const orderedFields=spinFields(ordered);
  orderedFields[0].focus(); typeText(orderedFields[0],'2025'); typeText(orderedFields[1],'12'); typeText(orderedFields[2],'31'); await tick();
  expect(spinValue(ordered)==='2025-12-31' && !find('.mantine-MaskedDateInput-dropdown'),'ordered mask and no dropdown');
  const birthday=find('.mantine-DatePickerInput-input');
  birthday.focus(); key(birthday,'ArrowDown'); await tick(); await tick();
  const pickerPanel=()=>find('[data-dates-dropdown]');
  expect(pickerPanel()?.contains(document.activeElement) && birthday.ariaExpanded==='true','date picker keyboard opens and traps focus');
  if(pickerPanel())dateButton(pickerPanel(),'2024-02-24')?.click();
  await tick(); await tick();
  expect(birthday.textContent==='February 24, 2024' && find('input[name=birthday]').value==='2024-02-24'&& document.activeElement===birthday,'date picker formats, serializes and restores focus');
  birthday.closest('.mantine-DatePickerInput-wrapper').querySelector('[aria-label=Clear]')?.click(); await tick();
  expect(find('input[name=birthday]').value==='','clear picker');
  const monthInput=find('.mantine-MonthPickerInput-input');
  monthInput.click(); await tick(); await tick();
  if(pickerPanel())dateButton(pickerPanel(),'2024-01-01')?.click();
  await tick();
  expect(monthInput.textContent==='January 2024, March 2024, May 2024'&&monthInput.ariaExpanded==='true','multiple picker sorts without closing');
  if(pickerPanel())key(pickerPanel(),'Escape'); await tick();
  expect(monthInput.ariaExpanded==='false','escape closes date picker');
  const yearsInput=find('.mantine-YearPickerInput-input');
  yearsInput.click(); await tick(); await tick();
  if(pickerPanel())dateButton(pickerPanel(),'2022-01-01')?.click();
  await tick();
  expect(find('input[name=annual]').value==='2022-01-01 –' && yearsInput.ariaExpanded==='true','partial range is retained during selection');
  if(pickerPanel())key(pickerPanel(),'Escape'); await tick();
  expect(find('input[name=annual]').value===''&&!pickerPanel(),'dismiss incomplete range');
  const editableDate=find('.mantine-DateInput-input');
  editableDate.focus(); typeText(editableDate,'29/02/2024'); await tick();
  expect(find('input[name=d]').value==='2024-02-29' && pickerPanel(),'date input parsing');
  typeText(editableDate,'31/02/2024'); await tick(); editableDate.blur(); await tick();
  expect(editableDate.value==='29/02/2024' && !pickerPanel(),'restore last valid date on blur');
  const [inlineClock,rangeClock]=rust.querySelectorAll('.mantine-InlineDateTimePicker-root');
  const inlineTime=inlineClock.querySelector('.mantine-TimePicker-input');
  dateButton(inlineClock,'2024-02-20').click(); await tick();
  expect(document.activeElement===spinFields(inlineTime)[0]&&spinValue(inlineTime)==='13:32:47'&&dateActive(inlineClock).join()==='2024-02-20','inline date change preserves time and focuses it');
  inlineClock.querySelector('[data-level-control]').click(); await tick();
  expect(!inlineTime.getBoundingClientRect().height,'hide time outside month view');
  dateButton(inlineClock,'2024-02-01')?.click(); await tick();
  expect(inlineTime.getBoundingClientRect().height>0,'show time after drill down');
  const [rangeStart,rangeEnd]=rangeClock.querySelectorAll('.mantine-TimePicker-input');
  key(spinFields(rangeEnd)[1],'ArrowUp'); await tick();
  expect(spinValue(rangeStart)==='07:45'&&rangeClock.querySelector('.mantine-InlineDateTimePicker-rangeInfo').textContent==='20/02/2024 07:45 – 26/02/2024 18:31','independent range time values');
  const [meet,period]=rust.querySelectorAll('button.mantine-DateTimePicker-input');
  meet.click(); await tick(); await tick();
  const meetingDate=()=>find('input[name=meeting]').value;
  if(pickerPanel()){
    expect(dateButton(pickerPanel(),'2024-02-21')?.disabled,'date-time lower calendar boundary');
    dateButton(pickerPanel(),'2024-02-22')?.click(); await tick();
    const hours=spinFields(pickerPanel())[0];
    if(hours){typeText(hours,'03'); await tick(); key(hours,'Enter');}
  }
  await tick(); await tick();
  expect(meetingDate()==='2024-02-22 09:00:00' && meet.textContent==='22/02/2024 09:00:00' && !pickerPanel(),'date-time clamps at submit and closes on Enter');
  period.click(); await tick(); await tick();
  if(pickerPanel()){
    dateButton(pickerPanel(),'2024-02-14')?.click(); await tick();
    expect(period.textContent==='14/02/2024 08:30 – ...','incomplete date-time range label');
    dateButton(pickerPanel(),'2024-02-19')?.click(); await tick();
    pickerPanel().querySelector('[aria-label=Submit]')?.click();
  }
  await tick(); await tick();
  expect(find('input[name=period]').value==='2024-02-14 08:30:00 – 2024-02-19 08:30:00'&&!pickerPanel(),'range submit uses both default times');
  const multiPanel=[...rust.querySelectorAll('.mantine-DatePicker-calendar')].find(p=>p.querySelectorAll('[data-month-level]').length===2);
  if(multiPanel){
    const lastFeb=dateButton(multiPanel,'2024-02-29');
    lastFeb.focus(); key(lastFeb,'ArrowRight'); await tick(); await tick();
    expect(document.activeElement===dateButton(multiPanel,'2024-03-01')&&multiPanel.querySelector('[data-level-control]').textContent==='February 2024','calendar crosses columns without paging');
  }else expect(false,'multiple calendars');
  const modalMonth=[...rust.querySelectorAll('.mantine-MonthPickerInput-input')].at(-1);
  modalMonth.click(); await tick(); await tick();
  const monthDialog=document.querySelector('dialog[open] [data-dates-dropdown]');
  expect(monthDialog?.contains(document.activeElement),'modal picker focus');
  if(monthDialog) dateButton(monthDialog,'2024-08-01')?.click();
  await tick(); await tick();
  expect(modalMonth.ariaExpanded==='false'&&find('input[name=modal-month]').value==='2024-08-01','modal picker selection');
  const presetInput=[...rust.querySelectorAll('.mantine-TimePicker-input')].at(-1);
  spinFields(presetInput)[0].focus(); await tick(); await tick();
  find('.mantine-TimePicker-presetControl')?.click(); await tick();
  expect(spinValue(presetInput)==='13:45'&&!find('.mantine-TimePicker-presetControl'),'grouped time preset and auto dismissal');
  const stamp=[...rust.querySelectorAll('.mantine-DateInput-input')].at(-1);
  stamp.focus(); typeText(stamp,'21/07/2025 08:14:22'); await tick(); stamp.blur(); await tick();
  expect(find('input[name=stamp]').value==='2025-07-21 08:14:22'&&stamp.value==='21/07/2025 08:14:22','free form date and time round trip');
  const limitedDate=find('input[name=bounds]').closest('.mantine-MaskedDateInput-input');
  const limitedFields=spinFields(limitedDate);
  limitedFields[0].focus(); pasteInto(limitedFields[0],'18.02.2024'); await tick();
  expect(spinValue(limitedDate)==='2024-02-18','custom date separators');
  limitedFields[2].focus(); typeText(limitedFields[2],'2025'); await tick(); limitedFields[2].blur(); await tick();
  expect(spinValue(limitedDate)==='2024-02-29'&&limitedFields[0].value==='29','masked date clamps on blur');
  const readonlyRange=find('button[data-dates-input][data-read-only]');
  readonlyRange.click(); await tick();
  expect(!pickerPanel()&&find('input[name=readonly-range]').value==='2024-06-02 – 2024-06-07','read-only date range is inert and serializable');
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
