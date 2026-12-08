"use strict";

const $ = id => document.getElementById(id);
const LIMIT = 2 * 1024 ** 3;
const slug = /^[a-z0-9][a-z0-9_-]{0,63}$/;
const digest = /^[0-9a-f]{64}$/;
let account = null;
let credential = "";
let createAfterLogin = false;
let selected = null;
let at = null;
let fileToReplace = null;
let repos = [];
let graphEpoch = 0;
const models = new Map();
const states = new Map();

function el(tag, className = "", text = "") {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text) node.textContent = text;
  return node;
}
function action(label, run, variant = "subtle compact") {
  const node = el("button", `button ${variant}`, label);
  node.type = "button";
  node.addEventListener("click", run);
  return node;
}
function state(name) {
  if (!states.has(name)) states.set(name, { head: null, revs: new Map(), queue: [], busy: false, paused: null, fileLimit: 60, message: "", error: false, loading: false });
  return states.get(name);
}
function repoFor(name) { return models.get(name); }
function repoPath(name) { return `/v1/repos/${encodeURIComponent(name)}`; }
function canWrite(repo) { return Boolean(repo && account && repo.owner === account.mind); }
function message(error) { return error instanceof Error ? error.message : String(error); }
function errorFor(code, body = "") {
  const err = new Error(body.trim().slice(0, 360) || `Request failed (${code}).`);
  err.status = code;
  return err;
}
async function request(path, { method = "GET", data, token } = {}) {
  const headers = {};
  if (token) headers.Authorization = `Bearer ${token}`;
  if (data !== undefined) headers["Content-Type"] = "application/json";
  const res = await fetch(path, { method, headers, body: data === undefined ? undefined : JSON.stringify(data), cache: "no-store" });
  if (!res.ok) throw errorFor(res.status, await res.text());
  return res.status === 204 || method === "PUT" ? null : res.json();
}
function localToken(value) {
  try {
    if (value === undefined) return sessionStorage.getItem("memespace-token") || "";
    if (value) sessionStorage.setItem("memespace-token", value);
    else sessionStorage.removeItem("memespace-token");
  } catch { /* Private mode may block browser storage. Login still works for this page. */ }
  return "";
}
function setAccount(next, token = "") {
  account = next;
  credential = token;
  localToken(token);
  $("account-action").textContent = account ? "Sign out" : "Sign in";
  $("account-mind").hidden = !account;
  $("account-mind").textContent = account ? `@${account.mind}` : "";
  renderDetail();
}
function setNotice(name, text, isError = false) {
  const s = state(name);
  s.message = text;
  s.error = isError;
  if (name === selected) renderNotice(s);
}
function renderNotice(s) {
  const notice = $("detail-status");
  notice.hidden = !s.message;
  notice.toggleAttribute("data-error", s.error);
  notice.textContent = s.message;
}

function renderGraph() {
  const clusters = new Map();
  for (const repo of repos) {
    if (!clusters.has(repo.owner)) clusters.set(repo.owner, []);
    clusters.get(repo.owner).push(repo);
  }
  $("graph-count").textContent = `${repos.length} ${repos.length === 1 ? "Meme" : "Memes"} · ${clusters.size} ${clusters.size === 1 ? "Mind" : "Minds"}`;
  const graph = $("graph");
  // Keep selection/focus if a graph refresh follows an upload.
  const focusKey = graph.contains(document.activeElement) ? document.activeElement.dataset.meme : null;
  let focusTarget = null;
  const content = document.createDocumentFragment();
  for (const [owner, items] of clusters) {
    const group = el("section", "cluster");
    group.setAttribute("aria-label", `Memes by ${owner}`);
    const branch = el("div", "branch");
    branch.setAttribute("aria-hidden", "true");
    const children = el("div", "children");
    for (const repo of items) {
      const button = el("button", "meme-node", repo.name);
      button.type = "button";
      button.dataset.meme = repo.name;
      button.toggleAttribute("data-published", Boolean(repo.head));
      button.setAttribute("aria-pressed", String(selected === repo.name));
      button.addEventListener("click", () => void selectRepo(repo.name, null, true));
      children.append(button);
      if (repo.name === focusKey) focusTarget = button;
    }
    group.append(el("span", "mind-node", `@${owner}`), branch, children);
    content.append(group);
  }
  graph.replaceChildren(content);
  if (focusTarget) focusTarget.focus({ preventScroll: true });
}
async function loadGraph() {
  const epoch = ++graphEpoch;
  $("refresh-graph").disabled = true;
  try {
    const list = await request("/v1/repos");
    if (epoch !== graphEpoch) return;
    if (!Array.isArray(list)) throw new Error("The server returned an invalid graph registry.");
    repos = [...list].sort((a, b) => a.owner.localeCompare(b.owner) || a.name.localeCompare(b.name));
    models.clear();
    for (const repo of repos) models.set(repo.name, repo);
    $("graph-status").textContent = repos.length ? "" : "No Memes yet. Build one to put the first node on the atlas.";
    renderGraph();
  } catch (error) {
    if (epoch === graphEpoch) $("graph-status").textContent = message(error);
    throw error;
  } finally { if (epoch === graphEpoch) $("refresh-graph").disabled = false; }
}
function upsertRepo(repo) {
  models.set(repo.name, repo);
  repos = [...models.values()].sort((a, b) => a.owner.localeCompare(b.owner) || a.name.localeCompare(b.name));
  $("graph-status").textContent = "";
  renderGraph();
}
function setLocation() {
  const url = new URL(location.href);
  if (selected) url.searchParams.set("meme", selected); else url.searchParams.delete("meme");
  if (at) url.searchParams.set("revision", at); else url.searchParams.delete("revision");
  history.replaceState(null, "", url);
}
function acceptHead(name, rev) {
  const s = state(name);
  s.head = rev;
  if (rev) s.revs.set(rev.id, rev);
  const repo = repoFor(name);
  if (repo && repo.head !== (rev?.id || null)) upsertRepo({ ...repo, head: rev?.id || null });
}
async function refreshHead(name) {
  // A 404 means the new public node is still empty. Do not mask an access/connection failure.
  try { return await request(`${repoPath(name)}/head`); }
  catch (error) { if (error.status === 404 && !repoFor(name)?.head) return null; throw error; }
}
async function getRevision(name, id) {
  const s = state(name);
  if (s.revs.has(id)) return s.revs.get(id);
  const rev = await request(`${repoPath(name)}/revisions/${encodeURIComponent(id)}`);
  s.revs.set(rev.id, rev);
  return rev;
}
async function selectRepo(name, revision = null, focus = false) {
  if (!repoFor(name)) return;
  selected = name;
  at = revision;
  setLocation();
  renderGraph();
  const s = state(name);
  s.fileLimit = 60;
  if (!s.busy && !s.head) s.loading = true;
  renderDetail();
  if (focus) {
    $("meme-title").focus({ preventScroll: true });
    if (matchMedia("(max-width: 770px)").matches) $("meme-title").scrollIntoView({ block: "start" });
  }
  try {
    if (!s.busy) {
      const before = s.head;
      const response = await refreshHead(name);
      if (!s.busy && before === s.head) acceptHead(name, response);
    }
    if (revision) await getRevision(name, revision);
  } catch (error) { setNotice(name, message(error), true); }
  finally { s.loading = false; if (selected === name) renderDetail(); }
}
function bytes(n) {
  for (const unit of ["B", "KiB", "MiB", "GiB", "TiB"]) {
    if (n < 1024 || unit === "TiB") return `${n.toLocaleString(undefined, { maximumFractionDigits: unit === "B" ? 0 : 1 })} ${unit}`;
    n /= 1024;
  }
}
function detailRow(name, meta) {
  const row = el("li");
  const info = el("span", "item-info");
  info.append(el("span", "item-name", name), el("span", "item-meta", meta));
  const controls = el("span", "item-actions");
  row.append(info, controls);
  return { row, controls };
}
function renderDetail() {
  const name = selected;
  const repo = repoFor(name);
  $("welcome").hidden = Boolean(repo);
  $("detail").hidden = !repo;
  $("detail").closest("section").setAttribute("aria-labelledby", repo ? "meme-title" : "pane-title");
  if (!repo) return;
  const s = state(name);
  const viewing = at ? s.revs.get(at) : s.head;
  $("meme-owner").textContent = `Meme / @${repo.owner}`;
  $("meme-title").textContent = name;
  $("snapshot-label").textContent = viewing
    ? `${at && at !== s.head?.id ? "Earlier snapshot" : "Latest snapshot"} · ${viewing.id.slice(0, 12)}`
    : s.loading ? "Loading latest snapshot…" : at ? "Snapshot not available." : "Open to read · Waiting for its first file";
  $("uploads").hidden = !canWrite(repo) || (at && at !== s.head?.id);
  renderNotice(s);
  renderQueue();
  const files = Object.entries(viewing?.manifest?.files || {}).sort(([a], [b]) => a.localeCompare(b));
  const emptyFiles = $("files-empty");
  emptyFiles.hidden = Boolean(files.length);
  emptyFiles.textContent = s.loading ? "Loading files…" : at && !viewing ? "No files loaded for this snapshot." : "No files in this Meme yet.";
  $("file-count").textContent = files.length ? `${files.length} ${files.length === 1 ? "file" : "files"}` : "";
  $("more-files").hidden = files.length <= s.fileLimit;
  $("file-list").replaceChildren(...files.slice(0, s.fileLimit).map(([path, file]) => {
    const { row, controls } = detailRow(path, bytes(file.len));
    const a = el("a", "button subtle compact", "Download");
    const search = new URLSearchParams({ path });
    a.href = `${repoPath(name)}/revisions/${encodeURIComponent(viewing.id)}/file?${search}`;
    a.download = path.split("/").at(-1);
    a.setAttribute("aria-label", `Download ${path}`);
    controls.append(a);
    if (canWrite(repo) && (!at || at === s.head?.id)) {
      const replace = action("Replace", () => {
        fileToReplace = { name, path };
        $("replacement-input").click();
      });
      replace.setAttribute("aria-label", `Replace ${path}`);
      controls.append(replace);
    }
    return row;
  }));
  renderHistory(name);
}
function renderHistory(name) {
  const s = state(name);
  const chain = [];
  let rev = s.head;
  const visited = new Set();
  while (rev && !visited.has(rev.id)) {
    visited.add(rev.id);
    chain.push(rev);
    rev = s.revs.get(rev.parent);
  }
  if (at && s.revs.has(at) && !visited.has(at)) chain.push(s.revs.get(at));
  $("history-empty").hidden = Boolean(chain.length);
  $("history-list").replaceChildren(...chain.map(entry => {
    const date = new Date(entry.created_unix * 1000).toLocaleString();
    const isCurrent = (at || s.head?.id) === entry.id;
    const { row, controls } = detailRow(`${entry.id.slice(0, 12)}${entry.id === s.head?.id ? " · Latest" : ""}`, `${date} · @${entry.author}`);
    const button = action(isCurrent ? "Viewing" : "Open", () => {
      at = entry.id === s.head?.id ? null : entry.id;
      setLocation();
      renderDetail();
    });
    button.disabled = isCurrent;
    button.setAttribute("aria-label", `${isCurrent ? "Viewing" : "Open"} snapshot ${entry.id.slice(0, 12)}`);
    controls.append(button);
    return row;
  }));
  $("latest").hidden = !at || at === s.head?.id;
  $("older").hidden = !chain.find(entry => entry.parent && !s.revs.has(entry.parent));
}
async function older() {
  if (!selected) return;
  const name = selected;
  const s = state(name);
  let oldest = s.head;
  const seen = new Set();
  while (oldest?.parent && s.revs.has(oldest.parent) && !seen.has(oldest.id)) {
    seen.add(oldest.id);
    oldest = s.revs.get(oldest.parent);
  }
  let id = oldest?.parent;
  const button = $("older");
  button.disabled = true;
  try {
    for (let count = 0; id && count < 5; count++) { id = (await getRevision(name, id)).parent; }
    if (selected === name) renderHistory(name);
  } catch (error) { setNotice(name, message(error), true); }
  finally { button.disabled = false; }
}

let decision = Promise.resolve();
async function confirmOverwrite(paths) {
  // Serialize prompts, even if the user switches to a different Meme.
  const result = decision.then(() => new Promise(resolve => {
    $("replace-message").textContent = `${paths.length === 1 ? paths[0] : `${paths.length} tracked files`} will be replaced in the latest snapshot. Earlier versions will stay in history.`;
    const dlg = $("replace");
    dlg.returnValue = "skip";
    dlg.addEventListener("close", () => resolve(dlg.returnValue === "replace"), { once: true });
    dlg.showModal();
  }));
  decision = result.catch(() => {});
  return result;
}
async function enqueue(files, target = null) {
  const name = target?.name || selected;
  if (!canWrite(repoFor(name))) return;
  const s = state(name);
  const adds = [];
  const duplicates = new Set();
  for (const file of files) {
    const path = target?.path || file.webkitRelativePath || file.name;
    if (duplicates.has(path) || s.queue.some(j => j.path === path && ["waiting", "sending"].includes(j.status))) continue;
    duplicates.add(path);
    adds.push({
      file, path, status: file.size > LIMIT ? "error" : "waiting", progress: 0,
      msg: file.size > LIMIT ? "Exceeds the 2 GiB per-file limit." : "Waiting", permanent: file.size > LIMIT,
    });
  }
  if (!adds.length) return;
  if (duplicates.size !== files.length) setNotice(name, "A duplicate path is already queued. It was added only once.");
  const replacements = adds.filter(job => !job.permanent && s.head?.manifest?.files[job.path]);
  const allow = !replacements.length || await confirmOverwrite(replacements.map(job => job.path));
  for (const job of adds) {
    const hash = s.head?.manifest?.files[job.path]?.hash;
    if (hash && !allow && replacements.includes(job)) continue;
    job.overwriteHash = replacements.includes(job) && allow ? hash : undefined;
    s.queue.push(job);
  }
  if (selected === name) renderQueue();
  void runQueue(name);
}
function sendFile(name, parent, job, token, update) {
  return new Promise((resolve, reject) => {
    const search = new URLSearchParams({ path: job.path });
    if (parent) search.set("parent", parent);
    const xhr = new XMLHttpRequest();
    job.xhr = xhr;
    xhr.open("PUT", `${repoPath(name)}/files?${search}`);
    xhr.setRequestHeader("Authorization", `Bearer ${token}`);
    xhr.setRequestHeader("Content-Type", "application/octet-stream");
    xhr.upload.onprogress = e => {
      job.progress = e.lengthComputable && e.total ? e.loaded / e.total : 0;
      job.msg = job.progress >= 1 ? "Verifying and saving snapshot…" : `Uploading ${Math.round(job.progress * 100)}%`;
      update();
    };
    xhr.onload = () => {
      if (xhr.status < 200 || xhr.status >= 300) return reject(errorFor(xhr.status, xhr.responseText));
      try {
        const revision = JSON.parse(xhr.responseText);
        if (!digest.test(revision.id) || !revision.manifest?.files) throw new Error();
        resolve(revision);
      } catch { reject(new Error("The server returned an invalid snapshot. Check the latest files before retrying.")); }
    };
    xhr.onerror = () => reject(new Error("Connection interrupted. Check the latest files before retrying."));
    xhr.onabort = () => { const error = new Error("Canceled"); error.name = "AbortError"; reject(error); };
    xhr.send(job.file);
  });
}
async function runQueue(name) {
  const s = state(name);
  if (s.busy || s.paused) return;
  s.busy = true;
  try {
    for (const job of s.queue) {
      if (job.status !== "waiting") continue;
      if (!canWrite(repoFor(name)) || !credential) {
        job.status = "error"; job.msg = "Sign in as the owner, then retry."; continue;
      }
      const current = s.head?.manifest?.files[job.path]?.hash;
      if (current && current !== job.overwriteHash && !await confirmOverwrite([job.path])) {
        job.status = "canceled"; job.msg = "Replacement skipped"; continue;
      }
      if (job.status !== "waiting") continue;
      if (!canWrite(repoFor(name)) || !credential) {
        job.status = "error"; job.msg = "Sign in as the owner, then retry."; continue;
      }
      job.status = "sending";
      job.progress = 0;
      job.msg = "Uploading…";
      if (selected === name) renderQueue();
      try {
        const previous = s.head?.id;
        const rev = await sendFile(name, previous, job, credential, () => {
          if (selected === name && job.currentRow?.isConnected) paintJob(job, job.currentRow);
        });
        acceptHead(name, rev);
        job.status = "done";
        job.msg = previous === rev.id ? "Already tracked · no change" : `Tracked · ${rev.id.slice(0, 12)}`;
        job.file = null; // Release the browser File reference.
        if (selected === name) renderDetail();
      } catch (error) {
        job.status = error.name === "AbortError" ? "canceled" : "error";
        job.msg = error.name === "AbortError" ? "Canceled · checking latest snapshot" : message(error);
        try { acceptHead(name, await refreshHead(name)); }
        catch { /* Keep the last known head; retry requires another refresh. */ }
        if (selected === name) renderDetail();
        // Keep later jobs waiting after an uncertain or conflicting result.
        if (job.status === "error") {
          s.paused = job;
          setNotice(name, "The queue is paused. Review the latest files, then use Retry or cancel the failed file.", true);
          break;
        }
      } finally { job.xhr = null; }
    }
  } finally { s.busy = false; if (selected === name) renderQueue(); }
}
function paintJob(job, row) {
  const meta = row.querySelector(".item-meta");
  if (meta) meta.textContent = job.msg;
  const progress = row.querySelector("progress");
  if (progress) progress.value = job.progress;
}
function renderQueue() {
  const queue = $("queue");
  const name = selected;
  if (!name) { queue.replaceChildren(); return; }
  const s = state(name);
  const active = s.queue.filter(job => ["waiting", "sending", "error"].includes(job.status));
  const finished = s.queue.filter(job => ["done", "canceled"].includes(job.status));
  const visible = [...active.slice(0, 40), ...finished.slice(-12).reverse()];
  $("queue-controls").hidden = !s.queue.length;
  $("queue-count").textContent = s.queue.length > visible.length
    ? `${visible.length} of ${s.queue.length} transfers shown; ${active.length} active or waiting.` : `${s.queue.length} transfers`;
  $("clear-queue").disabled = s.busy || !finished.length;
  queue.replaceChildren(...visible.map(job => {
    const { row, controls } = detailRow(job.path, job.msg);
    job.currentRow = row;
    row.dataset.state = job.status;
    if (job.status === "sending") {
      const p = el("progress");
      p.max = 1; p.value = job.progress;
      p.setAttribute("aria-label", `Upload progress for ${job.path}`);
      row.querySelector(".item-info").append(p);
    }
    if (["waiting", "sending", "error"].includes(job.status) && !job.permanent) controls.append(action("Cancel", () => {
      if (job.xhr) { job.xhr.abort(); return; }
      job.status = "canceled"; job.msg = "Canceled"; job.file = null;
      if (s.paused === job) { s.paused = null; setNotice(name, ""); }
      if (selected === name) renderQueue();
      void runQueue(name);
    }));
    if (["canceled", "error"].includes(job.status) && job.file && !job.permanent) controls.append(action("Retry", async () => {
      try {
        acceptHead(name, await refreshHead(name));
        job.overwriteHash = undefined; // Reconfirm any replacements after a failed attempt.
        job.status = "waiting"; job.msg = "Waiting";
        if (s.paused === job) { s.paused = null; setNotice(name, ""); }
        if (selected === name) renderDetail();
        void runQueue(name);
      } catch (error) { setNotice(name, message(error), true); }
    }));
    return row;
  }));
}

function openAuth(createNext = false) {
  createAfterLogin = createNext;
  $("auth-error").textContent = "";
  $("credential").value = "";
  $("auth").showModal();
}
function openCreate() {
  $("create-error").textContent = "";
  $("slug").value = "";
  $("create").showModal();
}
$("account-action").addEventListener("click", () => {
  if (!account) { openAuth(); return; }
  for (const s of states.values()) for (const job of s.queue) if (job.xhr) job.xhr.abort();
  setAccount(null);
});
$("credential-kind").addEventListener("change", () => {
  $("credential-label").textContent = $("credential-kind").selectedOptions[0].textContent;
  $("credential").value = "";
  $("auth-error").textContent = "";
});
$("auth-form").addEventListener("submit", async event => {
  event.preventDefault();
  const submit = event.submitter;
  if (submit) submit.disabled = true;
  $("auth-error").textContent = "";
  try {
    const entered = $("credential").value.trim();
    if (!digest.test(entered)) throw new Error("Enter the full 64-character code.");
    const token = $("credential-kind").value === "invite"
      ? (await request("/v1/login", { method: "POST", data: { invite: entered } })).token : entered;
    const mind = await request("/v1/me", { token });
    setAccount(mind, token);
    $("credential").value = "";
    $("auth").close();
    if (createAfterLogin) openCreate();
    createAfterLogin = false;
  } catch (error) { $("auth-error").textContent = message(error); }
  finally { if (submit) submit.disabled = false; }
});
$("create-button").addEventListener("click", () => account ? openCreate() : openAuth(true));
$("create-form").addEventListener("submit", async event => {
  event.preventDefault();
  const submit = event.submitter;
  if (submit) submit.disabled = true;
  $("create-error").textContent = "";
  try {
    const name = $("slug").value.trim();
    if (!slug.test(name)) throw new Error("Use 1–64 lowercase letters, numbers, underscores, or hyphens, starting with a letter or number.");
    if (!account) throw new Error("Sign in before creating a Meme.");
    if (repoFor(name)) throw new Error("A Meme with that name already exists.");
    await request(repoPath(name), { method: "PUT", token: credential });
    if (!repoFor(name)) upsertRepo({ name, owner: account.mind, head: null });
    $("create").close();
    await selectRepo(name, null, true);
    void loadGraph().catch(() => {});
  } catch (error) { $("create-error").textContent = message(error); }
  finally { if (submit) submit.disabled = false; }
});
for (const button of document.querySelectorAll("[data-close]")) button.addEventListener("click", () => $(button.dataset.close).close());
$("refresh-graph").addEventListener("click", async () => {
  try { await loadGraph(); } catch { return; }
  if (selected && repoFor(selected)) await selectRepo(selected, at);
});
$("latest").addEventListener("click", () => { if (selected) void selectRepo(selected); });
$("older").addEventListener("click", () => void older());
$("more-files").addEventListener("click", () => { if (selected) { state(selected).fileLimit += 60; renderDetail(); } });
$("clear-queue").addEventListener("click", () => {
  if (!selected) return;
  const s = state(selected);
  // Avoid replacing the queue array while its worker is iterating it.
  for (let i = s.queue.length - 1; i >= 0; i--) {
    const job = s.queue[i];
    if (!s.busy && ["done", "canceled"].includes(job.status)) s.queue.splice(i, 1);
  }
  renderQueue();
});
$("pick-files").addEventListener("click", () => $("files-input").click());
$("pick-folder").hidden = !("webkitdirectory" in $("folder-input"));
$("pick-folder").addEventListener("click", () => $("folder-input").click());
for (const id of ["files-input", "folder-input", "replacement-input"]) {
  $(id).addEventListener("change", event => {
    const input = event.currentTarget;
    const target = id === "replacement-input" ? fileToReplace : null;
    const files = [...input.files];
    input.value = "";
    fileToReplace = null;
    void enqueue(files, target).catch(error => { if (selected) setNotice(selected, message(error), true); });
  });
}
const drop = $("drop-zone");
for (const type of ["dragover", "dragenter"]) drop.addEventListener(type, event => {
  event.preventDefault();
  if (event.dataTransfer?.types.includes("Files")) drop.setAttribute("data-over", "");
});
drop.addEventListener("dragleave", event => { if (!drop.contains(event.relatedTarget)) drop.removeAttribute("data-over"); });
drop.addEventListener("drop", event => {
  event.preventDefault();
  drop.removeAttribute("data-over");
  const items = [...(event.dataTransfer?.items || [])];
  if (items.some(item => item.webkitGetAsEntry?.()?.isDirectory)) {
    if (selected) setNotice(selected, "Use Choose folder to upload a directory and preserve its paths.", true);
    return;
  }
  void enqueue([...(event.dataTransfer?.files || [])]).catch(error => { if (selected) setNotice(selected, message(error), true); });
});
window.addEventListener("dragover", event => { if (event.dataTransfer?.types.includes("Files")) event.preventDefault(); });
window.addEventListener("drop", event => { if (event.dataTransfer?.types.includes("Files")) event.preventDefault(); });

async function init() {
  const token = localToken();
  if (token) {
    try { setAccount(await request("/v1/me", { token }), token); }
    catch (error) { if (error.status === 401) localToken(""); }
  }
  await loadGraph();
  const params = new URLSearchParams(location.search);
  const name = params.get("meme");
  const revision = params.get("revision");
  if (name && repoFor(name)) await selectRepo(name, digest.test(revision || "") ? revision : null);
}
void init().catch(() => { /* The graph status shows the user what failed. */ });
