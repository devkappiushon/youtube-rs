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
if (location.hostname.endsWith(".github.io")) {
  form.innerHTML = '<a href="https://youtube-rs.gettarane.workers.dev/#release">Join the waitlist on our website ↗</a>';
}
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
