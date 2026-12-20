// Minimal DOM and drawing-call counters for Node integration tests.
// No layout, timing or WebView is simulated.
module.exports = function harness(html) {
  const noop = () => {};
  let frames = 0;
  function element(tag) {
    return {
      tag,
      children: [],
      dataset: {},
      focus: noop,
      click() { if (!this.disabled) return this.onclick?.(); },
      classList: { toggle: noop },
      style: { setProperty: noop },
      append(...children) {
        this.children.push(...children);
      },
      get lastChild() {
        return this.children.at(-1);
      },
      replaceChildren(...children) {
        this.children = children;
      },
      showModal() {
        this.open = true;
      },
      close() {
        this.open = false;
      },
      getContext() {
        return {
          canvas: this,
          save: noop,
          restore: noop,
          fillRect() {
            frames++;
          },
          beginPath: noop,
          arc: noop,
          fill: noop,
          stroke: noop,
          createRadialGradient() {
            return { addColorStop: noop };
          },
          fillText: noop,
          measureText: () => ({ width: 50 }),
          moveTo: noop,
          lineTo: noop,
          drawImage: noop,
          strokeRect: noop,
          roundRect: noop,
          ellipse: noop,
          setLineDash: noop,
        };
      },
      clientWidth: 1024,
      clientHeight: 720,
    };
  }
  const els = Object.fromEntries(
    [...html.matchAll(/ id="([^"]+)"/g)].map((m) => [m[1], element()]),
  );
  const nav = [0, 1, 3, 8].map((speed) => ({
    ...element(),
    dataset: { speed },
  }));
  const samples = Array.from({ length: 4 }, element);
  const events = {};
  const doc = {
    addEventListener: (name, fn) => {
      events[name] = fn;
    },
    querySelector: (q) =>
      q === "dialog[open]" ? Object.values(els).find((x) => x.open) : null,
    getElementById: (id) => {
      if (els[id]) return els[id];
      const queue = [...(els.paper?.children || [])];
      while (queue.length) {
        const item = queue.pop();
        if (item?.id === id) return item;
        if (item?.children) queue.push(...item.children);
      }
      return null;
    },
    createElement: element,
    querySelectorAll: (q) => (q === "nav button" ? nav : samples),
  };
  return { noop, els, doc, nav, samples, events, frames: () => frames };
};
