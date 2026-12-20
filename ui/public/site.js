const root = document.documentElement;
const embed = root.hasAttribute("data-embed");
const system = matchMedia("(prefers-color-scheme: dark)");
const themeKey = "mantine-ui-scheme";
const theme = document.querySelector("#theme");
const themes = document.querySelector("#themes");
const single = document.body.classList.contains("ui-single");
const examples = [...document.querySelectorAll(".ui-example")];
const status = document.querySelector("#ui-status");
let statusTimer;

function notify(message) {
  clearTimeout(statusTimer);
  status.textContent = message;
  statusTimer = setTimeout(() => status.textContent = "", 2400);
}

const preference = () => localStorage.getItem(themeKey) || "auto";
const resolveTheme = pref => pref === "auto" ? (system.matches ? "dark" : "light") : pref;
function applyTheme() {
  const pref = preference();
  const current = resolveTheme(pref);
  if (root.dataset.mantineColorScheme !== current) root.dataset.mantineColorScheme = current;
  for (const option of themes.children) {
    option.setAttribute("aria-pressed", option.dataset.scheme === pref);
  }
}
function showThemes(show) {
  theme.setAttribute("aria-expanded", show);
  themes.hidden = !show;
  if (show) themes.querySelector('[aria-pressed="true"]').focus();
}
theme.onclick = () => showThemes(themes.hidden);
themes.onclick = event => {
  const option = event.target.closest("[data-scheme]");
  if (!option) return;
  localStorage.setItem(themeKey, option.dataset.scheme);
  applyTheme();
  showThemes(false);
  theme.focus();
};
document.addEventListener("click", event => {
  if (!event.target.closest(".ui-appearance")) showThemes(false);
});
system.addEventListener("change", applyTheme);
window.addEventListener("storage", event => {
  if (event.key === themeKey) applyTheme();
});
applyTheme();

// The Rust theme toggle also updates the root color scheme.
if (document.getElementById("action-toggle")) {
  new MutationObserver(() => {
    if (root.dataset.mantineColorScheme !== resolveTheme(preference())) {
      localStorage.setItem(themeKey, root.dataset.mantineColorScheme);
      applyTheme();
    }
  }).observe(root, { attributes: true, attributeFilter: ["data-mantine-color-scheme"] });
}

const search = document.querySelector("#search-dialog");
const field = search.querySelector("input");
const results = search.querySelector("#results");
const start = document.querySelector("#start-dialog");
const shortcut = document.querySelector(".ui-search-open");
if (/Mac|iPhone|iPad/.test(navigator.platform)) shortcut.querySelector("kbd").textContent = "⌘ K";
for (const dialog of [search, start]) {
  dialog.querySelector("[data-dismiss]").onclick = () => dialog.close();
  dialog.addEventListener("click", e => {
    if (e.target === dialog) dialog.close();
  });
}
document.querySelector("[data-start]")?.addEventListener("click", () => start.showModal());

let entries;
let selection;
function choose(index) {
  const links = results.querySelectorAll("a");
  if (!links.length) {
    field.removeAttribute("aria-activedescendant");
    return;
  }
  selection = (index + links.length) % links.length;
  links.forEach((a, i) => a.setAttribute("aria-selected", i === selection));
  field.setAttribute("aria-activedescendant", links[selection].id);
  links[selection].scrollIntoView({ block: "nearest" });
}
function filter() {
  if (!entries) return;
  const normalize = text => text.toLowerCase().replace(/[\s_-]+/g, "");
  const input = field.value.trim().toLowerCase();
  const words = input.split(/\s+/).map(normalize);
  const query = words.join("");
  const list = entries.map(([title, category, link, name]) => {
    const main = normalize(title);
    const key = normalize(name);
    const tags = main + " " + key + " " + normalize(category);
    const score = title.toLowerCase() === input ? 6 :
      key === query ? 5 : main === query ? 4 :
      main.startsWith(query) || key.startsWith(query) ? 3 :
      words.every(w => main.includes(w) || key.includes(w)) ? 2 : 1;
    return { title, category, link, tags, score };
  }).filter(x => words.every(word => x.tags.includes(word)))
    .sort((a, b) => b.score - a.score).slice(0, query ? 15 : 8);
  results.replaceChildren();
  list.forEach(({ title, category, link }, i) => {
    const a = document.createElement("a");
    a.setAttribute("role", "option");
    a.tabIndex = -1;
    a.id = "result-" + i;
    a.href = link;
    const sub = document.createElement("small");
    sub.textContent = category;
    a.append(title, sub);
    a.onpointermove = () => choose(i);
    a.onclick = () => search.close();
    results.append(a);
  });
  if (!list.length) {
    const p = document.createElement("p");
    p.textContent = "No matching components";
    results.append(p);
  }
  choose(0);
}

async function openSearch() {
  if (search.open || start.open) return;
  field.value = "";
  search.showModal();
  field.focus();
  try {
    entries ??= await (await fetch("search.json")).json();
    filter();
  } catch {
    results.textContent = "Could not load components. Reopen search to retry.";
  }
}
shortcut.onclick = openSearch;
field.oninput = filter;
field.onkeydown = e => {
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    choose(selection + (e.key === "ArrowDown" ? 1 : -1));
  } else if (e.key === "Enter") {
    results.querySelector('[aria-selected="true"]')?.click();
  }
};
document.addEventListener("keydown", event => {
  if (event.key === "Escape" && !themes.hidden) {
    showThemes(false);
    theme.focus();
  }
  if (embed || event.defaultPrevented) return;
  const typing = event.target.matches("input,textarea,[contenteditable=true]");
  if (((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") ||
      (!typing && event.key === "/" && !event.ctrlKey && !event.metaKey && !event.altKey)) {
    event.preventDefault();
    openSearch();
  }
});

const jump = document.querySelector(".ui-jump");
if (jump) jump.onchange = () => {
  if (jump.value) location.hash = jump.value;
  jump.value = "";
};

function selectFile(code, index) {
  code.querySelectorAll("[data-file]").forEach(b => b.setAttribute("aria-pressed", b.dataset.file === index));
  code.querySelectorAll("[data-source]").forEach(pre => pre.hidden = pre.dataset.source !== index);
}
async function switchView(card, view) {
  const preview = view === "preview";
  const code = card.querySelector(".ui-code");
  card.querySelector(".ui-stage").hidden = !preview;
  card.querySelector(".ui-mobile").hidden = !preview;
  card.querySelectorAll("[data-view]").forEach(b => b.setAttribute("aria-pressed", b.dataset.view === view));
  code.hidden = preview;
  if (single && !embed) {
    const url = new URL(location.href);
    if (preview) url.searchParams.delete("view"); else url.searchParams.set("view", view);
    history.replaceState(null, "", url);
  }
  if (!preview && !code.childElementCount) {
    code.textContent = "Loading source…";
    try {
      const response = await fetch("code/" + card.id + ".html");
      if (!response.ok) throw new Error(response.status);
      code.innerHTML = await response.text();
    } catch {
      code.textContent = "Could not load the source. Select Code to retry.";
    }
  }
}

function mobilePreview(card, button) {
  const stage = card.querySelector(".ui-stage");
  const mobile = button.getAttribute("aria-pressed") !== "true";
  button.setAttribute("aria-pressed", mobile);
  stage.querySelector(".ui-paper").hidden = mobile;
  if (mobile) {
    const frame = document.createElement("iframe");
    frame.title = "Mobile preview: " + card.querySelector("h1,h2").textContent;
    frame.src = "component/" + card.id + "/?embed";
    frame.className = "ui-frame";
    stage.append(frame);
  } else {
    stage.querySelector("iframe").remove();
  }
}

for (const card of document.querySelectorAll(".ui-canvas")) {
  card.addEventListener("click", async event => {
    const b = event.target.closest("button");
    if (!b || b.closest(".ui-stage")) return;
    if (b.dataset.view) switchView(card, b.dataset.view);
    if (b.dataset.file !== undefined) selectFile(card, b.dataset.file);
    if (b.classList.contains("ui-mobile")) mobilePreview(card, b);
    if (b.hasAttribute("data-copy")) {
      const element = card.querySelector(".ui-code pre:not([hidden]) code");
      try {
        await navigator.clipboard.writeText(element.textContent);
        b.toggleAttribute("data-copied", true);
        notify("Copied to clipboard");
        setTimeout(() => b.removeAttribute("data-copied"), 1800);
      } catch {
        getSelection().selectAllChildren(element);
        notify("Code selected. Use Copy to copy it.");
      }
    }
  });
  if (single && new URLSearchParams(location.search).get("view") === "code") switchView(card, "code");
}

if (examples.length) {
  try {
    const { default: init, mount } = await import("./mantine_ui.js");
    await init({ module_or_path: new URL("./mantine_ui_bg.wasm", import.meta.url) });
    for (const el of examples) {
      mount(el, el.dataset.example);
      el.removeAttribute("aria-busy");
      el.addEventListener("click", e => {
        if (e.target.closest('a[href="#"]')) e.preventDefault();
      });
    }
    if (embed) {
      const stage = document.querySelector(".ui-stage");
      new ResizeObserver(() => parent.postMessage({ height: stage.scrollHeight }, location.origin)).observe(stage);
    } else if (location.hash) {
      document.getElementById(location.hash.slice(1))?.scrollIntoView({ block: "start" });
    }
  } catch (err) {
    console.error(err);
    for (const el of examples.filter(el => el.hasAttribute("aria-busy"))) {
      el.removeAttribute("aria-busy");
      el.textContent = "Preview failed to load. Reload the page to retry.";
    }
  }
}
window.addEventListener("message", event => {
  if (event.origin !== location.origin || !Number.isFinite(event.data?.height)) return;
  for (const frame of document.querySelectorAll(".ui-frame")) {
    if (frame.contentWindow === event.source) frame.style.height = event.data.height + "px";
  }
});
