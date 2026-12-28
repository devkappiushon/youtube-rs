const figure = document.querySelector("figure");
const controls = figure.querySelectorAll("button");
for (const control of controls) {
  control.addEventListener("click", () => {
    const music = control.dataset.mode === "music";
    figure.classList.toggle("music", music);
    for (const item of controls)
      item.setAttribute("aria-pressed", String(item === control));
    figure.querySelector(".screen-id").textContent = music ? "CH 02" : "CH 01";
    figure.querySelector("img").alt = music
      ? "Illustration of a vinyl record"
      : "Illustration of a sailboat crossing a lake at sunset";
  });
}

const trailer = document.querySelector("#demo video");
const scenes = document.querySelector(".scenes");
const chapters = [...scenes.querySelectorAll("button")];
if (trailer.canPlayType("video/mp4")) {
  scenes.hidden = false;
  if (matchMedia("(max-width: 600px)").matches)
    trailer.poster = "./trailer-square.jpg";
  const play = time => {
    trailer.currentTime = time;
    trailer.play().catch(() => trailer.focus());
  };
  document.querySelector(".watch").addEventListener("click", event => {
    if (!event.ctrlKey && !event.metaKey && !event.shiftKey) play(0);
  });
  for (const chapter of chapters)
    chapter.onclick = () => play(Number(chapter.dataset.time));
  function highlight() {
    const current = chapters.findLast(item => Number(item.dataset.time) <= trailer.currentTime);
    for (const item of chapters)
      item.setAttribute("aria-current", String(item === current));
  }
  trailer.addEventListener("timeupdate", highlight);
  highlight();
}

const live = document.querySelector("#live");
async function refreshCount() {
  if (document.hidden || location.hostname.endsWith(".github.io")) return;
  try {
    const {count} = await (await fetch("/api/presence", {signal: AbortSignal.timeout(9000)})).json();
    if (!Number.isSafeInteger(count) || count < 0) throw new Error();
    live.textContent = count + " in app";
    live.title = "Active desktop sessions in the last 100 seconds";
    live.hidden = false;
  } catch {
    live.hidden = true;
  }
}
document.addEventListener("visibilitychange", refreshCount);
setInterval(refreshCount, 30000);
refreshCount();

const form = document.querySelector("#signup");
const result = document.querySelector("#signup-result");
const button = form.querySelector("button");
form.addEventListener("submit", async event => {
  event.preventDefault();
  const fields = new FormData(form);
  const data = {email: fields.get("email"), beta: fields.has("beta"), launch: fields.has("launch")};
  if (!data.beta && !data.launch) {
    result.textContent = "Choose at least one update.";
    return;
  }
  button.disabled = true;
  result.textContent = "Joining…";
  try {
    const response = await fetch("/api/signup", {
      method: "POST", headers: {"Content-Type": "application/json"},
      body: JSON.stringify(data), signal: AbortSignal.timeout(12000),
    });
    if (response.status === 429) result.textContent = "Please wait a minute and try again.";
    else if (response.status === 400) result.textContent = "Check your email address and try again.";
    else if (response.status !== 204) throw new Error();
    else {
      form.reset();
      result.textContent = "You’re on the list. We’ll email you about your selections.";
    }
  } catch {
    result.textContent = "We couldn’t save your signup. Please try again.";
  } finally {
    button.disabled = false;
  }
});

const platforms = [
  ["Windows", "64-bit · unsigned", {windows:"Installer", "windows-zip":"Portable ZIP"}],
  ["macOS", "Apple silicon · not notarized", {macos:"Disk image", "macos-zip":"ZIP"}],
  ["Linux", "x86_64", {linux:"AppImage", "linux-deb":"Debian / Ubuntu", "linux-arch":"Arch", "linux-rpm":"RPM", "linux-tar":"Tarball"}],
];

function element(tag, text) {
  const node = document.createElement(tag);
  node.textContent = text;
  return node;
}

function link(label, url) {
  const a = element("a", label);
  a.href = url;
  return a;
}

function selectRelease(release, selected) {
  for (const item of document.querySelectorAll("#channels button"))
    item.setAttribute("aria-pressed", String(item === selected));
  document.querySelector("#downloads > p").hidden = release.tag !== "v0.5.0-beta.5";
  const packages = document.querySelector("#packages");
  packages.replaceChildren();
  for (const [title, description, targets] of platforms) {
    const card = document.createElement("article");
    card.append(element("h3", title), element("small", description));
    for (const [key, label] of Object.entries(targets)) {
      const file = release.assets[key];
      if (!file) continue;
      const a = link(label, file.url);
      a.append(element("small", Math.ceil(file.size / 1048576) + " MB ↓"));
      card.append(a);
    }
    if (card.querySelector("a")) packages.append(card);
  }
  const repo = "https://github.com/manish0467/youtube-rs";
  const info = document.querySelector("#verification");
  info.replaceChildren(link("SHA-256 checksums", release.assets.checksums.url));
  if (release.assets["checksums-extra"])
    info.append(" · ", link("Arch and RPM checksums", release.assets["checksums-extra"].url));
  if (release.assets["mac-notices"])
    info.append(" · ", link("Mac notices and sources", release.assets["mac-notices"].url));
  if (release.assets["checksums-mac"])
    info.append(" · ", link("Mac supplement checksum", release.assets["checksums-mac"].url));
  info.append(" · ", link("Release notes", repo + "/releases/tag/" + release.tag),
    " · ", link("Source", release.assets.source?.url ?? (repo + "/tree/" + release.tag)),
    " · ", link("Install guide", repo + "/blob/main/docs/distribution.md"));
}

async function loadReleases() {
  if (location.hostname.endsWith(".github.io")) {
    for (const a of document.querySelectorAll('a[href="#release"]'))
      a.href = "https://youtube-rs.gettarane.workers.dev/#release";
    form.replaceChildren(link("Downloads and email updates ↗", "https://youtube-rs.gettarane.workers.dev/#release"));
    return;
  }
  const availability = document.querySelector("#availability");
  const channels = document.querySelector("#channels");
  try {
    const response = await fetch("/api/latest", {signal: AbortSignal.timeout(10000)});
    if (!response.ok) throw new Error();
    const data = await response.json();
    if (!data) return;
    for (const key of ["stable", "beta"]) {
      const release = data[key];
      if (!release) continue;
      const tab = element("button", (key === "stable" ? "Stable " : "Beta ") + release.version);
      tab.onclick = () => selectRelease(release, tab);
      channels.append(tab);
    }
    channels.firstChild.click();
    document.querySelector("#downloads").hidden = false;
    document.querySelector("#release h2").firstChild.nodeValue = "Downloads";
    document.querySelector(".tag").textContent = data.stable ? "Stable release" : "Public beta";
    document.querySelector("nav a[href='#release']").textContent = "Downloads";
    document.querySelector(".action").firstChild.nodeValue = "Download ";
    availability.textContent = data.downloads.toLocaleString("en-US") + " package downloads across public releases. Verify the checksum before installing.";
    if (data.stable) form.hidden = true;
  } catch {
    availability.replaceChildren("Downloads couldn’t load. ", link("Check GitHub Releases ↗", "https://github.com/manish0467/youtube-rs/releases"));
  }
}
loadReleases();
