const tablist = document.querySelector('[role="tablist"]');
const tabs = [...tablist.querySelectorAll('[role="tab"]')];
const panels = tabs.map((tab) => document.getElementById(tab.getAttribute("aria-controls")));
// The hash names no element id, so a deep link selects a tab without scrolling the page.
const hashOf = (panel) => `#${panel.id.replace("panel-", "")}`;
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
let current = 0;
let swapId = 0;

function placeIndicator() {
  const tab = tabs[current];
  tablist.style.setProperty("--indicator-x", `${tab.offsetLeft}px`);
  tablist.style.setProperty("--indicator-w", `${tab.offsetWidth}px`);
}

// At a fractional offset text renders softer and slightly shifted, so a smoothly eased slide visibly
// sharpens when it stops. Each keyframe here holds a whole device pixel, timed as a quadratic ease-out.
function slideIn(panel, distance) {
  const steps = Math.max(1, Math.round(Math.abs(distance) * devicePixelRatio));
  const frames = [];
  for (let i = 0; i <= steps; i++) {
    const left = 1 - i / steps;
    frames.push({
      offset: 1 - Math.sqrt(left),
      easing: "steps(1, end)",
      opacity: 1 - left * left,
      transform: `translateX(${distance * left}px)`,
    });
  }
  panel.animate(frames, { duration: 240, delay: 80, fill: "backwards" });
}

function select(index, { focus = false, byUser = false } = {}) {
  const previous = panels[current];
  const direction = Math.sign(index - current);
  const animate = byUser && direction !== 0 && !reducedMotion.matches;
  const id = ++swapId;
  current = index;
  tabs.forEach((tab, i) => {
    const selected = i === index;
    const keepVisible = selected || (animate && panels[i] === previous);
    tab.setAttribute("aria-selected", String(selected));
    tab.tabIndex = selected ? 0 : -1;
    if (keepVisible) panels[i].hidden = false;
    panels[i].getAnimations().forEach((animation) => animation.cancel());
    panels[i].inert = animate && panels[i] === previous;
    panels[i].hidden = !keepVisible;
  });
  placeIndicator();
  if (focus) tabs[index].focus();
  if (!byUser) return;
  history.replaceState(null, "", hashOf(panels[index]));
  if (!animate) return;
  // The panels share one grid cell. The old one is nearly gone before the new one shows,
  // so the two texts never blend. 24px matches the mobile page padding, so nothing overflows.
  const exit = previous.animate(
    [
      { opacity: 1, transform: "none" },
      { opacity: 0, transform: `translateX(${direction * -12}px)` },
    ],
    { duration: 100, fill: "forwards" },
  );
  exit.onfinish = () => {
    if (id !== swapId) return;
    previous.hidden = true;
    previous.inert = false;
    exit.cancel();
  };
  slideIn(panels[index], direction * 24);
}

tabs.forEach((tab, i) => {
  tab.addEventListener("click", () => select(i, { byUser: true }));
  tab.addEventListener("keydown", (event) => {
    const last = tabs.length - 1;
    const next = { ArrowRight: i === last ? 0 : i + 1, ArrowLeft: i === 0 ? last : i - 1, Home: 0, End: last }[
      event.key
    ];
    if (next === undefined) return;
    event.preventDefault();
    select(next, { focus: true, byUser: true });
  });
});

document.documentElement.classList.add("js");
tablist.hidden = false;
select(Math.max(0, panels.findIndex((panel) => hashOf(panel) === location.hash)));

// Tab widths change when the web font loads and when the layout reflows.
const observer = new ResizeObserver(placeIndicator);
observer.observe(tablist);
tabs.forEach((tab) => observer.observe(tab));
// Slide only on user changes, not into the first position or when the web font changes tab widths.
document.fonts.ready.then(() =>
  requestAnimationFrame(() => requestAnimationFrame(() => tablist.classList.add("animated"))),
);
