const tablist = document.querySelector('[role="tablist"]');
const tabs = [...tablist.querySelectorAll('[role="tab"]')];
const panels = tabs.map((tab) => document.getElementById(tab.getAttribute("aria-controls")));
// The hash names no element id, so a deep link selects a tab without scrolling the page.
const hashOf = (panel) => `#${panel.id.replace("panel-", "")}`;
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
let current = 0;

function placeIndicator() {
  const tab = tabs[current];
  tablist.style.setProperty("--indicator-x", `${tab.offsetLeft}px`);
  tablist.style.setProperty("--indicator-w", `${tab.offsetWidth}px`);
}

function select(index, { focus = false, byUser = false } = {}) {
  const previous = panels[current];
  const direction = Math.sign(index - current);
  current = index;
  tabs.forEach((tab, i) => {
    const selected = i === index;
    tab.setAttribute("aria-selected", String(selected));
    tab.tabIndex = selected ? 0 : -1;
    panels[i].getAnimations().forEach((animation) => animation.cancel());
    panels[i].inert = false;
    panels[i].hidden = !selected;
  });
  placeIndicator();
  if (focus) tabs[index].focus();
  if (!byUser) return;
  history.replaceState(null, "", hashOf(panels[index]));
  if (!direction || reducedMotion.matches) return;
  // The panels share one grid cell. The old one is nearly gone before the new one shows,
  // so the two texts never blend. 24px matches the mobile page padding, so nothing overflows.
  previous.hidden = false;
  previous.inert = true;
  previous.animate(
    [
      { opacity: 1, transform: "none" },
      { opacity: 0, transform: `translateX(${direction * -12}px)` },
    ],
    { duration: 100, fill: "forwards" },
  ).onfinish = () => {
    previous.hidden = true;
    previous.inert = false;
  };
  panels[index].animate(
    [
      { opacity: 0, transform: `translateX(${direction * 24}px)` },
      { opacity: 1, transform: "none" },
    ],
    { duration: 240, delay: 80, fill: "backwards", easing: "cubic-bezier(0.2, 0, 0, 1)" },
  );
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
// Slide only on user changes, not into the first position.
requestAnimationFrame(() => requestAnimationFrame(() => tablist.classList.add("animated")));
